use crate::*;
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
const MyStatic: [&[u8]; TR_N_KEYS as usize] = [
    b"",
    b"activeTorrentCount",
    b"active_torrent_count",
    b"activity-date",
    b"activityDate",
    b"activity_date",
    b"added",
    b"added-date",
    b"added.f",
    b"added6",
    b"added6.f",
    b"addedDate",
    b"added_date",
    b"address",
    b"alt-speed-down",
    b"alt-speed-enabled",
    b"alt-speed-time-begin",
    b"alt-speed-time-day",
    b"alt-speed-time-enabled",
    b"alt-speed-time-end",
    b"alt-speed-up",
    b"alt_speed_down",
    b"alt_speed_enabled",
    b"alt_speed_time_begin",
    b"alt_speed_time_day",
    b"alt_speed_time_enabled",
    b"alt_speed_time_end",
    b"alt_speed_up",
    b"announce",
    b"announce-ip",
    b"announce-ip-enabled",
    b"announce-list",
    b"announceState",
    b"announce_ip",
    b"announce_ip_enabled",
    b"announce_state",
    b"anti-brute-force-enabled",
    b"anti-brute-force-threshold",
    b"anti_brute_force_enabled",
    b"anti_brute_force_threshold",
    b"arguments",
    b"availability",
    b"bandwidth-priority",
    b"bandwidthPriority",
    b"bandwidth_priority",
    b"begin_piece",
    b"bind-address-ipv4",
    b"bind-address-ipv6",
    b"bind_address_ipv4",
    b"bind_address_ipv6",
    b"bitfield",
    b"blocklist-date",
    b"blocklist-enabled",
    b"blocklist-size",
    b"blocklist-update",
    b"blocklist-updates-enabled",
    b"blocklist-url",
    b"blocklist_date",
    b"blocklist_enabled",
    b"blocklist_size",
    b"blocklist_update",
    b"blocklist_updates_enabled",
    b"blocklist_url",
    b"blocks",
    b"bytesCompleted",
    b"bytes_completed",
    b"bytes_to_client",
    b"bytes_to_peer",
    b"cache-size-mb",
    b"cache_size_mib",
    b"clientIsChoked",
    b"clientIsInterested",
    b"clientName",
    b"client_is_choked",
    b"client_is_interested",
    b"client_name",
    b"code",
    b"comment",
    b"compact-view",
    b"compact_view",
    b"complete",
    b"config-dir",
    b"config_dir",
    b"cookies",
    b"corrupt",
    b"corruptEver",
    b"corrupt_ever",
    b"created by",
    b"creation date",
    b"creator",
    b"cumulative-stats",
    b"cumulative_stats",
    b"current-stats",
    b"current_stats",
    b"data",
    b"dateCreated",
    b"date_created",
    b"default-trackers",
    b"default_trackers",
    b"delete-local-data",
    b"delete_local_data",
    b"desiredAvailable",
    b"desired_available",
    b"destination",
    b"details-window-height",
    b"details-window-width",
    b"details_window_height",
    b"details_window_width",
    b"dht-enabled",
    b"dht_enabled",
    b"dnd",
    b"done-date",
    b"doneDate",
    b"done_date",
    b"download-dir",
    b"download-dir-free-space",
    b"download-queue-enabled",
    b"download-queue-size",
    b"downloadCount",
    b"downloadDir",
    b"downloadLimit",
    b"downloadLimited",
    b"downloadSpeed",
    b"download_count",
    b"download_dir",
    b"download_dir_free_space",
    b"download_limit",
    b"download_limited",
    b"download_queue_enabled",
    b"download_queue_size",
    b"download_speed",
    b"downloaded",
    b"downloaded-bytes",
    b"downloadedBytes",
    b"downloadedEver",
    b"downloaded_bytes",
    b"downloaded_ever",
    b"downloader_count",
    b"downloading-time-seconds",
    b"downloading_time_seconds",
    b"dropped",
    b"dropped6",
    b"e",
    b"editDate",
    b"edit_date",
    b"encoding",
    b"encryption",
    b"end_piece",
    b"error",
    b"errorString",
    b"error_string",
    b"eta",
    b"etaIdle",
    b"eta_idle",
    b"fields",
    b"file-count",
    b"fileStats",
    b"file_count",
    b"file_stats",
    b"filename",
    b"files",
    b"files-added",
    b"files-unwanted",
    b"files-wanted",
    b"filesAdded",
    b"files_added",
    b"files_unwanted",
    b"files_wanted",
    b"filter-mode",
    b"filter-text",
    b"filter-trackers",
    b"filter_mode",
    b"filter_text",
    b"filter_trackers",
    b"flagStr",
    b"flag_str",
    b"flags",
    b"format",
    b"free-space",
    b"free_space",
    b"fromCache",
    b"fromDht",
    b"fromIncoming",
    b"fromLpd",
    b"fromLtep",
    b"fromPex",
    b"fromTracker",
    b"from_cache",
    b"from_dht",
    b"from_incoming",
    b"from_lpd",
    b"from_ltep",
    b"from_pex",
    b"from_tracker",
    b"group",
    b"group-get",
    b"group-set",
    b"group_get",
    b"group_set",
    b"hasAnnounced",
    b"hasScraped",
    b"has_announced",
    b"has_scraped",
    b"hashString",
    b"hash_string",
    b"haveUnchecked",
    b"haveValid",
    b"have_unchecked",
    b"have_valid",
    b"honorsSessionLimits",
    b"honors_session_limits",
    b"host",
    b"id",
    b"id_timestamp",
    b"idle-limit",
    b"idle-mode",
    b"idle-seeding-limit",
    b"idle-seeding-limit-enabled",
    b"idle_limit",
    b"idle_mode",
    b"idle_seeding_limit",
    b"idle_seeding_limit_enabled",
    b"ids",
    b"incomplete",
    b"incomplete-dir",
    b"incomplete-dir-enabled",
    b"incomplete_dir",
    b"incomplete_dir_enabled",
    b"info",
    b"inhibit-desktop-hibernation",
    b"inhibit_desktop_hibernation",
    b"ip_protocol",
    b"ipv4",
    b"ipv6",
    b"isBackup",
    b"isDownloadingFrom",
    b"isEncrypted",
    b"isFinished",
    b"isIncoming",
    b"isPrivate",
    b"isStalled",
    b"isUTP",
    b"isUploadingTo",
    b"is_backup",
    b"is_downloading_from",
    b"is_encrypted",
    b"is_finished",
    b"is_incoming",
    b"is_private",
    b"is_stalled",
    b"is_uploading_to",
    b"is_utp",
    b"jsonrpc",
    b"labels",
    b"lastAnnouncePeerCount",
    b"lastAnnounceResult",
    b"lastAnnounceStartTime",
    b"lastAnnounceSucceeded",
    b"lastAnnounceTime",
    b"lastAnnounceTimedOut",
    b"lastScrapeResult",
    b"lastScrapeStartTime",
    b"lastScrapeSucceeded",
    b"lastScrapeTime",
    b"lastScrapeTimedOut",
    b"last_announce_peer_count",
    b"last_announce_result",
    b"last_announce_start_time",
    b"last_announce_succeeded",
    b"last_announce_time",
    b"last_announce_timed_out",
    b"last_scrape_result",
    b"last_scrape_start_time",
    b"last_scrape_succeeded",
    b"last_scrape_time",
    b"last_scrape_timed_out",
    b"leecherCount",
    b"leecher_count",
    b"leftUntilDone",
    b"left_until_done",
    b"length",
    b"location",
    b"lpd-enabled",
    b"lpd_enabled",
    b"m",
    b"magnetLink",
    b"magnet_link",
    b"main-window-height",
    b"main-window-is-maximized",
    b"main-window-layout-order",
    b"main-window-width",
    b"main-window-x",
    b"main-window-y",
    b"main_window_height",
    b"main_window_is_maximized",
    b"main_window_layout_order",
    b"main_window_width",
    b"main_window_x",
    b"main_window_y",
    b"manualAnnounceTime",
    b"manual_announce_time",
    b"max-peers",
    b"maxConnectedPeers",
    b"max_connected_peers",
    b"max_peers",
    b"memory-bytes",
    b"memory-units",
    b"memory_bytes",
    b"memory_units",
    b"message",
    b"message-level",
    b"message_level",
    b"metadataPercentComplete",
    b"metadata_percent_complete",
    b"metadata_size",
    b"metainfo",
    b"method",
    b"move",
    b"msg_type",
    b"mtimes",
    b"name",
    b"nextAnnounceTime",
    b"nextScrapeTime",
    b"next_announce_time",
    b"next_scrape_time",
    b"nodes",
    b"nodes6",
    b"open-dialog-dir",
    b"open_dialog_dir",
    b"p",
    b"params",
    b"path",
    b"paused",
    b"pausedTorrentCount",
    b"paused_torrent_count",
    b"peer-congestion-algorithm",
    b"peer-limit",
    b"peer-limit-global",
    b"peer-limit-per-torrent",
    b"peer-port",
    b"peer-port-random-high",
    b"peer-port-random-low",
    b"peer-port-random-on-start",
    b"peer-socket-tos",
    b"peerIsChoked",
    b"peerIsInterested",
    b"peer_congestion_algorithm",
    b"peer_id",
    b"peer_is_choked",
    b"peer_is_interested",
    b"peer_limit",
    b"peer_limit_global",
    b"peer_limit_per_torrent",
    b"peer_port",
    b"peer_port_random_high",
    b"peer_port_random_low",
    b"peer_port_random_on_start",
    b"peer_socket_diffserv",
    b"peers",
    b"peers2",
    b"peers2-6",
    b"peers2_6",
    b"peersConnected",
    b"peersFrom",
    b"peersGettingFromUs",
    b"peersSendingToUs",
    b"peers_connected",
    b"peers_from",
    b"peers_getting_from_us",
    b"peers_sending_to_us",
    b"percentComplete",
    b"percentDone",
    b"percent_complete",
    b"percent_done",
    b"pex-enabled",
    b"pex_enabled",
    b"pidfile",
    b"piece",
    b"piece length",
    b"pieceCount",
    b"pieceSize",
    b"piece_count",
    b"piece_size",
    b"pieces",
    b"port",
    b"port-forwarding-enabled",
    b"port-is-open",
    b"port-test",
    b"port_forwarding_enabled",
    b"port_is_open",
    b"port_test",
    b"preallocation",
    b"preferred_transports",
    b"primary-mime-type",
    b"primary_mime_type",
    b"priorities",
    b"priority",
    b"priority-high",
    b"priority-low",
    b"priority-normal",
    b"priority_high",
    b"priority_low",
    b"priority_normal",
    b"private",
    b"progress",
    b"prompt-before-exit",
    b"prompt_before_exit",
    b"proxy_url",
    b"queue-move-bottom",
    b"queue-move-down",
    b"queue-move-top",
    b"queue-move-up",
    b"queue-stalled-enabled",
    b"queue-stalled-minutes",
    b"queuePosition",
    b"queue_move_bottom",
    b"queue_move_down",
    b"queue_move_top",
    b"queue_move_up",
    b"queue_position",
    b"queue_stalled_enabled",
    b"queue_stalled_minutes",
    b"rateDownload",
    b"rateToClient",
    b"rateToPeer",
    b"rateUpload",
    b"rate_download",
    b"rate_to_client",
    b"rate_to_peer",
    b"rate_upload",
    b"ratio-limit",
    b"ratio-limit-enabled",
    b"ratio-mode",
    b"ratio_limit",
    b"ratio_limit_enabled",
    b"ratio_mode",
    b"read-clipboard",
    b"read_clipboard",
    b"recently-active",
    b"recently_active",
    b"recheckProgress",
    b"recheck_progress",
    b"remote-session-enabled",
    b"remote-session-host",
    b"remote-session-https",
    b"remote-session-password",
    b"remote-session-port",
    b"remote-session-requres-authentication",
    b"remote-session-username",
    b"remote_session_enabled",
    b"remote_session_host",
    b"remote_session_https",
    b"remote_session_password",
    b"remote_session_port",
    b"remote_session_requires_authentication",
    b"remote_session_url_base_path",
    b"remote_session_username",
    b"removed",
    b"rename-partial-files",
    b"rename_partial_files",
    b"reqq",
    b"result",
    b"rpc-authentication-required",
    b"rpc-bind-address",
    b"rpc-enabled",
    b"rpc-host-whitelist",
    b"rpc-host-whitelist-enabled",
    b"rpc-password",
    b"rpc-port",
    b"rpc-socket-mode",
    b"rpc-url",
    b"rpc-username",
    b"rpc-version",
    b"rpc-version-minimum",
    b"rpc-version-semver",
    b"rpc-whitelist",
    b"rpc-whitelist-enabled",
    b"rpc_authentication_required",
    b"rpc_bind_address",
    b"rpc_enabled",
    b"rpc_host_whitelist",
    b"rpc_host_whitelist_enabled",
    b"rpc_password",
    b"rpc_port",
    b"rpc_socket_mode",
    b"rpc_url",
    b"rpc_username",
    b"rpc_version",
    b"rpc_version_minimum",
    b"rpc_version_semver",
    b"rpc_whitelist",
    b"rpc_whitelist_enabled",
    b"scrape",
    b"scrape-paused-torrents-enabled",
    b"scrapeState",
    b"scrape_paused_torrents_enabled",
    b"scrape_state",
    b"script-torrent-added-enabled",
    b"script-torrent-added-filename",
    b"script-torrent-done-enabled",
    b"script-torrent-done-filename",
    b"script-torrent-done-seeding-enabled",
    b"script-torrent-done-seeding-filename",
    b"script_torrent_added_enabled",
    b"script_torrent_added_filename",
    b"script_torrent_done_enabled",
    b"script_torrent_done_filename",
    b"script_torrent_done_seeding_enabled",
    b"script_torrent_done_seeding_filename",
    b"seconds-active",
    b"secondsActive",
    b"secondsDownloading",
    b"secondsSeeding",
    b"seconds_active",
    b"seconds_downloading",
    b"seconds_seeding",
    b"seed-queue-enabled",
    b"seed-queue-size",
    b"seedIdleLimit",
    b"seedIdleMode",
    b"seedRatioLimit",
    b"seedRatioLimited",
    b"seedRatioMode",
    b"seed_idle_limit",
    b"seed_idle_mode",
    b"seed_queue_enabled",
    b"seed_queue_size",
    b"seed_ratio_limit",
    b"seed_ratio_limited",
    b"seed_ratio_mode",
    b"seederCount",
    b"seeder_count",
    b"seeding-time-seconds",
    b"seeding_time_seconds",
    b"sequential_download",
    b"sequential_download_from_piece",
    b"session-close",
    b"session-count",
    b"session-get",
    b"session-id",
    b"session-set",
    b"session-stats",
    b"sessionCount",
    b"session_close",
    b"session_count",
    b"session_get",
    b"session_id",
    b"session_set",
    b"session_stats",
    b"show-backup-trackers",
    b"show-extra-peer-details",
    b"show-filterbar",
    b"show-notification-area-icon",
    b"show-options-window",
    b"show-statusbar",
    b"show-toolbar",
    b"show-tracker-scrapes",
    b"show_backup_trackers",
    b"show_extra_peer_details",
    b"show_filterbar",
    b"show_notification_area_icon",
    b"show_options_window",
    b"show_statusbar",
    b"show_toolbar",
    b"show_tracker_scrapes",
    b"sitename",
    b"size-bytes",
    b"size-units",
    b"sizeWhenDone",
    b"size_bytes",
    b"size_units",
    b"size_when_done",
    b"sleep-per-seconds-during-verify",
    b"sleep_per_seconds_during_verify",
    b"socket_address",
    b"sort-mode",
    b"sort-reversed",
    b"sort_mode",
    b"sort_reversed",
    b"source",
    b"speed",
    b"speed-Bps",
    b"speed-bytes",
    b"speed-limit-down",
    b"speed-limit-down-enabled",
    b"speed-limit-up",
    b"speed-limit-up-enabled",
    b"speed-units",
    b"speed_Bps",
    b"speed_bytes",
    b"speed_limit_down",
    b"speed_limit_down_enabled",
    b"speed_limit_up",
    b"speed_limit_up_enabled",
    b"speed_units",
    b"start-added-torrents",
    b"start-minimized",
    b"startDate",
    b"start_added_torrents",
    b"start_date",
    b"start_minimized",
    b"start_paused",
    b"status",
    b"statusbar-stats",
    b"statusbar_stats",
    b"tag",
    b"tcp-enabled",
    b"tcp_enabled",
    b"tier",
    b"time-checked",
    b"time_checked",
    b"torrent-add",
    b"torrent-added",
    b"torrent-added-notification-enabled",
    b"torrent-added-verify-mode",
    b"torrent-complete-notification-enabled",
    b"torrent-complete-sound-command",
    b"torrent-complete-sound-enabled",
    b"torrent-duplicate",
    b"torrent-get",
    b"torrent-reannounce",
    b"torrent-remove",
    b"torrent-rename-path",
    b"torrent-set",
    b"torrent-set-location",
    b"torrent-start",
    b"torrent-start-now",
    b"torrent-stop",
    b"torrent-verify",
    b"torrentCount",
    b"torrentFile",
    b"torrent_add",
    b"torrent_added",
    b"torrent_added_notification_enabled",
    b"torrent_added_verify_mode",
    b"torrent_complete_notification_enabled",
    b"torrent_complete_sound_command",
    b"torrent_complete_sound_enabled",
    b"torrent_complete_verify_enabled",
    b"torrent_count",
    b"torrent_duplicate",
    b"torrent_file",
    b"torrent_get",
    b"torrent_reannounce",
    b"torrent_remove",
    b"torrent_rename_path",
    b"torrent_set",
    b"torrent_set_location",
    b"torrent_start",
    b"torrent_start_now",
    b"torrent_stop",
    b"torrent_verify",
    b"torrents",
    b"totalSize",
    b"total_size",
    b"trackerAdd",
    b"trackerList",
    b"trackerRemove",
    b"trackerReplace",
    b"trackerStats",
    b"tracker_add",
    b"tracker_list",
    b"tracker_remove",
    b"tracker_replace",
    b"tracker_stats",
    b"trackers",
    b"trash-can-enabled",
    b"trash-original-torrent-files",
    b"trash_can_enabled",
    b"trash_original_torrent_files",
    b"umask",
    b"units",
    b"upload-slots-per-torrent",
    b"uploadLimit",
    b"uploadLimited",
    b"uploadRatio",
    b"uploadSpeed",
    b"upload_limit",
    b"upload_limited",
    b"upload_only",
    b"upload_ratio",
    b"upload_slots_per_torrent",
    b"upload_speed",
    b"uploaded",
    b"uploaded-bytes",
    b"uploadedBytes",
    b"uploadedEver",
    b"uploaded_bytes",
    b"uploaded_ever",
    b"url-list",
    b"use-global-speed-limit",
    b"use-speed-limit",
    b"use_global_speed_limit",
    b"use_speed_limit",
    b"ut_holepunch",
    b"ut_metadata",
    b"ut_pex",
    b"utp-enabled",
    b"utp_enabled",
    b"v",
    b"version",
    b"wanted",
    b"watch-dir",
    b"watch-dir-enabled",
    b"watch-dir-force-generic",
    b"watch_dir",
    b"watch_dir_enabled",
    b"watch_dir_force_generic",
    b"webseeds",
    b"webseedsSendingToUs",
    b"webseeds_sending_to_us",
    b"yourip",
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
        if shim::sv_ge(MyStatic[i.wrapping_sub(1)], MyStatic[i]) {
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
// same discipline as upstream: the runtime table is only touched by tr_quark_* functions, unsynchronised.
static my_runtime: crate::shim::Global<Vec<&'static [u8]>> = crate::shim::Global::new(|| Vec::new());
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
        let sit: usize = MyStatic[Sbegin..Send].partition_point(|e| *e < key) + Sbegin;
        if sit != Send && MyStatic[sit] == key {
//|         return std::distance(Sbegin, sit);
            return Some(((sit as isize) - (Sbegin as isize)) as tr_quark);
//|     }
        }
    }
//|
//|     /* was it added during runtime? */
//|     auto const rbegin = std::begin(my_runtime);
    let rbegin: usize = 0;
//|     auto const rend = std::end(my_runtime);
    // SAFETY: single-threaded access to the runtime quark table, as upstream.
    let rend: usize = unsafe { my_runtime.get() }.len();
//|     if (auto const rit = std::find(rbegin, rend, key); rit != rend)
//|     {
    {
        // SAFETY: single-threaded access to the runtime quark table, as upstream.
        let rit: usize = unsafe { my_runtime.get() }[rbegin..rend].iter().position(|e| *e == key).map_or(rend, |p| p.wrapping_add(rbegin));
        if rit != rend {
//|         return TR_N_KEYS + std::distance(rbegin, rit);
            return Some(((TR_N_KEYS as isize) + ((rit as isize) - (rbegin as isize))) as tr_quark);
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
//|     if (auto const prior = tr_quark_lookup(str); prior)
//|     {
    {
        let prior = tr_quark_lookup(str);
        if prior.is_some() {
//|         return *prior;
            return prior.unwrap();
//|     }
        }
    }
//|
//|     auto const ret = TR_N_KEYS + std::size(my_runtime);
    // SAFETY: single-threaded access to the runtime quark table, as upstream.
    let ret: usize = (TR_N_KEYS as usize).wrapping_add(unsafe { my_runtime.get() }.len());
//|     auto const len = std::size(str);
    let len: usize = str.len();
//|     auto* perma = new char[len + 1];
    let perma: *mut u8 = Box::into_raw(vec![0u8; len.wrapping_add(1)].into_boxed_slice()) as *mut u8;
//|     std::copy_n(std::begin(str), len, perma);
    // SAFETY: perma points to len + 1 writable bytes and does not overlap str.
    unsafe { std::ptr::copy_nonoverlapping(str.as_ptr(), perma, len); }
//|     perma[len] = '\0';
    // SAFETY: perma has len + 1 bytes, so index len is in bounds.
    unsafe { *perma.add(len) = 0; }
//|     my_runtime.emplace_back(perma);
    // SAFETY: perma is NUL-terminated and leaked (never freed), so the view is valid for the process lifetime; the runtime table is accessed single-threaded as upstream.
    unsafe { my_runtime.get().push(crate::shim::cstr_to_sv(perma as *const std::os::raw::c_char)); }
//|     return ret;
    return ret;
//| }
}
//|
//| std::string_view tr_quark_get_string_view(tr_quark q)
//| {
pub fn tr_quark_get_string_view(q: tr_quark) -> &'static [u8] {
//|     return q < TR_N_KEYS ? MyStatic[q] : my_runtime[q - TR_N_KEYS];
    // SAFETY: single-threaded access to the runtime quark table; index checked by the comparison, as upstream.
    // [upstream-bug: UB-quark-001]
    return if q < (TR_N_KEYS as usize) { MyStatic[q] } else { (unsafe { my_runtime.get() })[q.wrapping_sub(TR_N_KEYS as usize)] };
//| }
}

