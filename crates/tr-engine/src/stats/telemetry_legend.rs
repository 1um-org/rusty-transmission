//! Static telemetry Schema v2 legend documenting bucket bounds, enum indices, and array layouts.

/// Machine-readable static legend for all Schema v2 enum indices, histogram bounds, and arrays.
pub const TELEMETRY_LEGEND_JSON: &str = r#"{
  "schema_version": 2,
  "enums": {
    "meta.cfg_encryption_mode": {"0": "clear_preferred", "1": "encryption_preferred", "2": "encryption_required"},
    "process.prev_exit_reason": {"0": "unknown_or_ordinary", "1": "netns_rejoin"}
  },
  "buckets": {
    "ms_6": ["<=1ms", "2..=5ms", "6..=25ms", "26..=100ms", "101..=500ms", ">500ms"],
    "tracker_latency_gt500_4": ["501ms..=1s", "1001ms..=3s", "3001ms..=10s", ">10s"],
    "peer_session_duration_ms_6": ["<5s", "5s..30s", "30s..5m", "5m..30m", "30m..2h", ">=2h"],
    "http_pool_idle_age_ms_6": ["<=1s", "1s..=5s", "5s..=15s", "15s..=30s", "30s..=60s", ">60s"],
    "rss_kib_48h_ring": {"len": 48, "slot": "(unix_s / 3600) % 48"}
  },
  "process_notes": {
    "allocator": "std::alloc::System (glibc malloc on debian:trixie-slim with MALLOC_ARENA_MAX=2; workspace forbids unsafe_code so mallinfo2() is not called). Use smaps_*_kib_now from /proc/self/smaps_rollup alongside rss_anon_kib_now and vm_*_kib_now for OS-level breakdown.",
    "ctxt_switches": "process.ctxt_switches_{voluntary,nonvoluntary} are process-wide cumulative counters from getrusage(RUSAGE_SELF) ru_nvcsw/ru_nivcsw (fallback: /proc/self/status), strictly monotonic even when worker threads exit. process.task_ctxt_switches_{voluntary,nonvoluntary} are point-in-time sums over live threads in /proc/self/task/*/status and can decrease when idle workers are pruned.",
    "mem_gauges": ["mem_metainfo_bytes", "mem_torrent_buffers_bytes", "mem_torrent_resume_bytes", "mem_block_pool_bytes", "mem_peer_buffers_bytes", "mem_peer_mgr_bytes", "mem_utp_bytes", "mem_work_queues_bytes", "mem_blocklist_bytes"]
  },
  "arrays": {
    "process/rss_kib_48h_min": {"len": 48, "kind": "rss_kib_48h_ring"},
    "process/rss_kib_48h_max": {"len": 48, "kind": "rss_kib_48h_ring"},
    "reactor_disk/tick_lag_ms_buckets": {"len": 6, "bounds": "ms_6"},
    "reactor_disk/disk_jobs_by_kind": {
      "len": 8,
      "labels": ["Read", "Verify", "DurableWrite", "Io", "Upload", "Metadata", "Layout", "Sample"]
    },
    "reactor_disk/disk_wait_ms_by_kind": {"len": 48, "layout": "8 disk_jobs_by_kind x 6 ms_6"},
    "reactor_disk/disk_run_ms_by_kind": {"len": 48, "layout": "8 disk_jobs_by_kind x 6 ms_6"},
    "reactor_disk/disk_wait_ms_buckets": {"len": 6, "bounds": "ms_6"},
    "reactor_disk/disk_run_ms_buckets": {"len": 6, "bounds": "ms_6"},
    "reactor_disk/io_faults_by_kind": {"len": 4, "labels": ["Read", "Write", "Verify", "Layout"]},
    "reactor_disk/slow_handlers_by_kind": {
      "len": 10,
      "labels": ["Timer", "Command", "Completion", "DiskWait", "Peer", "Udp", "UtpCommand", "Handshake", "Tcp", "Dht"]
    },
    "transport/peers_by_source": {"len": 6, "labels": ["Incoming", "Lpd", "Tracker", "Dht", "PexOrLtep", "Resume"]},
    "transport/peer_disconnects_by_reason": {
      "len": 8,
      "labels": ["IdleTimeout", "RemoteEof", "IoError", "ProtocolError", "ChokeOrLimit", "Banned", "Duplicate", "StopOrShutdown"]
    },
    "transport/mse_failed_by_reason": {"len": 4, "labels": ["Eof", "Timeout", "Protocol", "IoOther"]},
    "transport/plain_failed_by_reason": {"len": 4, "labels": ["Eof", "Timeout", "Protocol", "IoOther"]},
    "transport/utp_rx_drops_by_reason": {"len": 3, "labels": ["Window", "Reorder", "Space"]},
    "transport/peer_session_duration_ms_buckets": {"len": 6, "bounds": "peer_session_duration_ms_6"},
    "transport/peer_redials_by_reason": {"len": 4, "labels": ["Fresh", "ShortSessionBackoff", "DialRetry", "RedundantSeedRetry"]},
    "transport/pre_admission_rejects_by_reason": {
      "len": 5,
      "labels": ["DuplicateIp", "PendingDialRace", "LimitRefusal", "BannedOrBlocked", "UnavailableTorrent"]
    },
    "swarm/strikes_by_reason": {"len": 3, "labels": ["Wire", "Metadata", "PieceHash"]},
    "swarm/corrupt_bytes_by_source": {"len": 3, "labels": ["Peer", "Webseed", "MixedOrUnattributed"]},
    "swarm/piece_hash_fail_by_source": {"len": 3, "labels": ["Peer", "Webseed", "MixedOrUnattributed"]},
    "discovery/dht_queries_by_kind": {"len": 4, "labels": ["Bootstrap", "Maintenance", "Lookup", "Announce"]},
    "discovery/tracker_latency_ms_buckets": {"len": 6, "bounds": "ms_6"},
    "discovery/tracker_outcomes_by_reason": {
      "len": 12,
      "labels": ["Ok", "Dns", "Tcp", "Tls", "Timeout", "Http4xx", "Http5xx", "Reject", "Malformed", "Privacy", "Local", "UdpSend"]
    },
    "discovery/tracker_latency_gt500_buckets": {"len": 4, "bounds": "tracker_latency_gt500_4"},
    "discovery/tracker_udp_outcomes_by_reason": {
      "len": 12,
      "labels": ["Ok", "Dns", "Tcp", "Tls", "Timeout", "Http4xx", "Http5xx", "Reject", "Malformed", "Privacy", "Local", "UdpSend"]
    },
    "discovery/tracker_udp_timeouts_by_phase": {"len": 3, "labels": ["Connect", "Announce", "Scrape"]},
    "discovery/webseed_errors_by_reason": {"len": 5, "labels": ["HttpStatus", "Timeout", "RangeMismatch", "Hash", "Other"]},
    "discovery/tracker_latency_ok_ms_buckets": {"len": 6, "bounds": "ms_6"},
    "discovery/tracker_latency_timeout_ms_buckets": {"len": 6, "bounds": "ms_6"},
    "network_privacy/ssrf_blocks_by_reason": {
      "len": 8,
      "labels": ["LocalRpc", "RestrictedProxyHost", "RedirectLimit", "HttpsDowngrade", "Nat64Local", "PrivateAddress", "NonRoutable", "Reserved"]
    },
    "network_privacy/http_pool_idle_age_ms_buckets": {"len": 6, "bounds": "http_pool_idle_age_ms_6"},
    "rpc/by_method": {
      "len": 24,
      "labels": [
        "free_space", "group_get", "group_set", "queue_move_bottom", "queue_move_down",
        "queue_move_top", "queue_move_up", "session_close", "session_get", "session_set",
        "session_stats", "torrent_get", "torrent_reannounce", "torrent_remove", "torrent_set",
        "torrent_set_location", "torrent_start", "torrent_start_now", "torrent_stop",
        "torrent_verify", "blocklist_update", "port_test", "torrent_add", "torrent_rename_path"
      ]
    },
    "rpc/http_status": {"len": 10, "labels": ["200", "204", "301", "401", "403", "404", "405", "409", "421", "other"]},
    "rpc/latency_ms_buckets": {"len": 6, "bounds": "ms_6"}
  }
}
"#;
