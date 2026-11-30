// Pairs from upstream api-compat-test.cc canConvertRpc.
pub(super) const PAIRS: [(&str, &str, &str); 18] = [
    (
        "BadFreeSpaceRequest",
        r#"{"arguments": {"path": "this/path/is/not/absolute"}, "method": "free-space", "tag": 39693}"#,
        r#"{"id": 39693, "jsonrpc": "2.0", "method": "free_space", "params": {"path":
            "this/path/is/not/absolute"}}"#,
    ),
    (
        "BadFreeSpaceResponse",
        r#"{"arguments": {}, "result": "directory path is not absolute", "tag": 39693}"#,
        r#"{"error": {"code": 3, "data": {"error_string": "directory path is not absolute"}, "message":
            "path is not absolute"}, "id": 39693, "jsonrpc": "2.0"}"#,
    ),
    (
        "WellFormedFreeSpaceRequest",
        r#"{"arguments": {"path": "/this/path/does/not/exist"}, "method": "free-space", "tag": 41414}"#,
        r#"{"id": 41414, "jsonrpc": "2.0", "method": "free_space", "params": {"path":
            "/this/path/does/not/exist"}}"#,
    ),
    (
        "WellFormedFreeSpaceResponse",
        r#"{"arguments": {"path": "/this/path/does/not/exist", "size-bytes": -1, "total_size": -1},
            "result": "success", "tag": 41414}"#,
        r#"{"id": 41414, "jsonrpc": "2.0", "result": {"path": "/this/path/does/not/exist", "size_bytes": -1,
            "total_size": -1}}"#,
    ),
    (
        "CurrentSessionGetJson",
        r#"{"method": "session-get", "tag": 0}"#,
        r#"{"id": 0, "jsonrpc": "2.0", "method": "session_get"}"#,
    ),
    (
        "CurrentSessionGetResponseJson",
        r#"{"arguments": {"alt-speed-down": 50, "alt-speed-enabled": false, "alt-speed-time-begin": 540,
            "alt-speed-time-day": 127, "alt-speed-time-enabled": false, "alt-speed-time-end":
            1020, "alt-speed-up": 50, "anti-brute-force-enabled": false,
            "anti-brute-force-threshold": 100, "blocklist-enabled": false, "blocklist-size": 0,
            "blocklist-url": "http://www.example.com/blocklist", "cache-size-mb": 4,
            "config-dir": "/home/user/.config/transmission", "default-trackers": "",
            "dht-enabled": true, "download-dir": "/home/user/Downloads",
            "download-dir-free-space": 2199023255552, "download-queue-enabled": true,
            "download-queue-size": 4, "encryption": "preferred", "idle-seeding-limit": 30,
            "idle-seeding-limit-enabled": false, "incomplete-dir": "/home/user/Downloads",
            "incomplete-dir-enabled": false, "lpd-enabled": false, "peer-limit-global": 200,
            "peer-limit-per-torrent": 50, "peer-port": 51413, "peer-port-random-on-start": false,
            "pex-enabled": true, "port-forwarding-enabled": true, "preferred_transports": ["utp",
            "tcp"], "queue-stalled-enabled": true, "queue-stalled-minutes": 30,
            "rename-partial-files": true, "reqq": 2000, "rpc-version": 18, "rpc-version-minimum":
            14, "rpc-version-semver": "6.0.0", "script-torrent-added-enabled": false,
            "script-torrent-added-filename": "", "script-torrent-done-enabled": false,
            "script-torrent-done-filename": "/home/user/scripts/script.sh",
            "script-torrent-done-seeding-enabled": false, "script-torrent-done-seeding-filename":
            "", "seed-queue-enabled": false, "seed-queue-size": 10, "seedRatioLimit": 2.0,
            "seedRatioLimited": false, "sequential_download": false, "session-id":
            "pdvuklydohaohwwluzpmpmllkaopzzlzzpvupkpuavhjhlzhyjfwoly", "speed-limit-down": 100.0,
            "speed-limit-down-enabled": false, "speed-limit-up": 100.0, "speed-limit-up-enabled":
            false, "start-added-torrents": true, "tcp-enabled": true,
            "trash-original-torrent-files": false, "units": {"memory-bytes": 1024,
            "memory-units": ["B", "KiB", "MiB", "GiB", "TiB"], "size-bytes": 1000, "size-units":
            ["B", "kB", "MB", "GB", "TB"], "speed-bytes": 1000, "speed-units": ["B/s", "kB/s",
            "MB/s", "GB/s", "TB/s"]}, "utp-enabled": true, "version":
            "4.1.0-beta.4 (b11bfd9712)"}, "result": "success", "tag": 40}"#,
        r#"{"id": 40, "jsonrpc": "2.0", "result": {"alt_speed_down": 50, "alt_speed_enabled": false,
            "alt_speed_time_begin": 540, "alt_speed_time_day": 127, "alt_speed_time_enabled":
            false, "alt_speed_time_end": 1020, "alt_speed_up": 50, "anti_brute_force_enabled":
            false, "anti_brute_force_threshold": 100, "blocklist_enabled": false,
            "blocklist_size": 0, "blocklist_url": "http://www.example.com/blocklist",
            "cache_size_mib": 4, "config_dir": "/home/user/.config/transmission",
            "default_trackers": "", "dht_enabled": true, "download_dir": "/home/user/Downloads",
            "download_dir_free_space": 2199023255552, "download_queue_enabled": true,
            "download_queue_size": 4, "encryption": "preferred", "idle_seeding_limit": 30,
            "idle_seeding_limit_enabled": false, "incomplete_dir": "/home/user/Downloads",
            "incomplete_dir_enabled": false, "lpd_enabled": false, "peer_limit_global": 200,
            "peer_limit_per_torrent": 50, "peer_port": 51413, "peer_port_random_on_start": false,
            "pex_enabled": true, "port_forwarding_enabled": true, "preferred_transports": ["utp",
            "tcp"], "queue_stalled_enabled": true, "queue_stalled_minutes": 30,
            "rename_partial_files": true, "reqq": 2000, "rpc_version": 18, "rpc_version_minimum":
            14, "rpc_version_semver": "6.0.0", "script_torrent_added_enabled": false,
            "script_torrent_added_filename": "", "script_torrent_done_enabled": false,
            "script_torrent_done_filename": "/home/user/scripts/script.sh",
            "script_torrent_done_seeding_enabled": false, "script_torrent_done_seeding_filename":
            "", "seed_queue_enabled": false, "seed_queue_size": 10, "seed_ratio_limit": 2.0,
            "seed_ratio_limited": false, "sequential_download": false, "session_id":
            "pdvuklydohaohwwluzpmpmllkaopzzlzzpvupkpuavhjhlzhyjfwoly", "speed_limit_down": 100.0,
            "speed_limit_down_enabled": false, "speed_limit_up": 100.0, "speed_limit_up_enabled":
            false, "start_added_torrents": true, "tcp_enabled": true,
            "trash_original_torrent_files": false, "units": {"memory_bytes": 1024,
            "memory_units": ["B", "KiB", "MiB", "GiB", "TiB"], "size_bytes": 1000, "size_units":
            ["B", "kB", "MB", "GB", "TB"], "speed_bytes": 1000, "speed_units": ["B/s", "kB/s",
            "MB/s", "GB/s", "TB/s"]}, "utp_enabled": true, "version":
            "4.1.0-beta.4 (b11bfd9712)"}}"#,
    ),
    (
        "CurrentTorrentGetJson",
        r#"{"arguments": {"fields": ["downloadDir", "downloadedEver", "editDate", "error", "errorString",
            "eta", "haveUnchecked", "haveValid", "id", "isFinished", "leftUntilDone",
            "manualAnnounceTime", "metadataPercentComplete", "name", "peersConnected",
            "peersGettingFromUs", "peersSendingToUs", "percentDone", "queuePosition",
            "rateDownload", "rateUpload", "recheckProgress", "seedRatioLimit", "seedRatioMode",
            "sizeWhenDone", "status", "uploadRatio", "uploadedEver", "webseedsSendingToUs"],
            "ids": "recently-active"}, "method": "torrent-get", "tag": 6}"#,
        r#"{"id": 6, "jsonrpc": "2.0", "method": "torrent_get", "params": {"fields": ["download_dir",
            "downloaded_ever", "edit_date", "error", "error_string", "eta", "have_unchecked",
            "have_valid", "id", "is_finished", "left_until_done", "manual_announce_time",
            "metadata_percent_complete", "name", "peers_connected", "peers_getting_from_us",
            "peers_sending_to_us", "percent_done", "queue_position", "rate_download",
            "rate_upload", "recheck_progress", "seed_ratio_limit", "seed_ratio_mode",
            "size_when_done", "status", "upload_ratio", "uploaded_ever",
            "webseeds_sending_to_us"], "ids": "recently_active"}}"#,
    ),
    (
        "CurrentPortTestErrorResponse",
        r#"{"arguments": {"ip_protocol": "ipv6"}, "result": "Couldn't test port: No Response (0)", "tag": 9}"#,
        r#"{"error": {"code": 8, "data": {"error_string": "Couldn't test port: No Response (0)", "result":
            {"ip_protocol": "ipv6"}}, "message": "HTTP error from backend service"}, "id": 9,
            "jsonrpc": "2.0"}"#,
    ),
    (
        "BadMethodNameResponse",
        r#"{"arguments": {}, "result": "no method name", "tag": 39693}"#,
        r#"{"error": {"code": -32601, "message": "Method not found"}, "id": 39693, "jsonrpc": "2.0"}"#,
    ),
    (
        "UnrecognisedInfoResponse",
        r#"{"arguments": {}, "result": "unrecognized info", "tag": 10}"#,
        r#"{"error": {"code": 4, "message": "unrecognized info"}, "id": 10, "jsonrpc": "2.0"}"#,
    ),
    (
        "CurrentFilesWantedResponseObjectJson",
        r#"{"arguments": {"torrents": [{"wanted": [0, 1, 1, 0]}, {"wanted": [1, 0, 1, 0, 1]}]}, "result":
            "success", "tag": 6}"#,
        r#"{"id": 6, "jsonrpc": "2.0", "result": {"torrents": [{"wanted": [false, true, true, false]}, {"wanted":
            [true, false, true, false, true]}]}}"#,
    ),
    (
        "CurrentFilesWantedResponseArrayJson",
        r#"{"arguments": {"torrents": [["comment", "wanted", "id"], ["id 1", [0, 1, 1, 0], 1], ["id 2", [1,
            0, 1, 0, 1], 2]]}, "result": "success", "tag": 6}"#,
        r#"{"id": 6, "jsonrpc": "2.0", "result": {"torrents": [["comment", "wanted", "id"], ["id 1", [false,
            true, true, false], 1], ["id 2", [true, false, true, false, true], 2]]}}"#,
    ),
    (
        "CurrentPreferEncryptionResponse",
        r#"{"arguments": {"encryption": "preferred"}, "result": "success", "tag": 6}"#,
        r#"{"id": 6, "jsonrpc": "2.0", "result": {"encryption": "preferred"}}"#,
    ),
    (
        "CurrentRequireEncryptionResponse",
        r#"{"arguments": {"encryption": "required"}, "result": "success", "tag": 6}"#,
        r#"{"id": 6, "jsonrpc": "2.0", "result": {"encryption": "required"}}"#,
    ),
    (
        "CurrentPreferClearResponse",
        r#"{"arguments": {"encryption": "tolerated"}, "result": "success", "tag": 6}"#,
        r#"{"id": 6, "jsonrpc": "2.0", "result": {"encryption": "allowed"}}"#,
    ),
    (
        "CurrentPreferEncryptionRequest",
        r#"{"arguments": {"encryption": "preferred"}, "method": "session-set", "tag": 6}"#,
        r#"{"id": 6, "jsonrpc": "2.0", "method": "session_set", "params": {"encryption": "preferred"}}"#,
    ),
    (
        "CurrentRequireEncryptionRequest",
        r#"{"arguments": {"encryption": "required"}, "method": "session-set", "tag": 6}"#,
        r#"{"id": 6, "jsonrpc": "2.0", "method": "session_set", "params": {"encryption": "required"}}"#,
    ),
    (
        "CurrentPreferClearRequest",
        r#"{"arguments": {"encryption": "tolerated"}, "method": "session-set", "tag": 6}"#,
        r#"{"id": 6, "jsonrpc": "2.0", "method": "session_set", "params": {"encryption": "allowed"}}"#,
    ),
];
