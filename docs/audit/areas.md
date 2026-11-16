# Reviewer areas (STEP 3)

Paths are relative to `crates/libtransmission/src/` unless they start with `crates/`, `tools/`, `docker/`, `scripts/`. `tests/x` = `crates/libtransmission/src/tests/x.rs`. Haiku findings for a source file `P` live at `docs/audit/files/P.md` (chunks: `P.partN.md`). Each area also owns any `*_test.rs` / test file named after its modules.

| Area | Output | Modules |
|---|---|---|
| A01 peer-mgr | `review/peer-mgr.md` | peer_mgr, peer_mgr_wishlist, peer_common, tests/peer_mgr_wishlist_test, tests/tr_peer_info_test |
| A02 peer-wire | `review/peer-wire.md` | peer_msgs, peer_io, peer_socket, handshake, peer_mse, bandwidth, tests/handshake_test, tests/peer_msgs_test |
| A03 torrent | `review/torrent.md` | torrent, torrent_ctor, torrent_queue, torrents, completion, tests/torrent_test, tests/torrent_queue_test, tests/torrents_test, tests/completion_test |
| A04 session | `review/session.md` | session, session_alt_speeds, session_id, session_thread, stats, tests/session_test, tests/session_alt_speeds_test, tests/settings_test |
| A05 rpc | `review/rpc.md` | rpcimpl, rpc_server, api_compat, tests/rpc_test, tests/api_compat_test |
| A06 announcer | `review/announcer.md` | announcer, announcer_common, announcer_http, announcer_udp, announce_list, tests/announce_list_test, tests/announcer_test, tests/announcer_udp_test |
| A07 metainfo | `review/metainfo.md` | torrent_metainfo, torrent_magnet, magnet_metainfo, torrent_files, file_piece_map, verify, makemeta, resume, block_info, tests/torrent_metainfo_test, tests/magnet_metainfo_test, tests/torrent_magnet_test, tests/torrent_files_test, tests/file_piece_map_test, tests/makemeta_test, tests/resume_test, tests/block_info_test |
| A08 variant | `review/variant.md` | variant, variant_benc, variant_json, benc, serializer, quark, interned_string, values, tests/variant_test, tests/serializer_tests, tests/json_test, tests/benc_test, tests/quark_test, tests/values_test |
| A09 disk-io | `review/disk-io.md` | file, file_posix, file_capacity, inout, open_files, cache, tr_buffer, lock_file, config_dir_lock, watchdir, watchdir_base, watchdir_generic, watchdir_inotify, tests/file_test, tests/open_files_test, tests/watchdir_test, tests/buffer_test, tests/copy_test, tests/rename_test, tests/remove_test, tests/move_test, tests/config_dir_lock_test |
| A10 net-web | `review/net-web.md` | net, web, web_utils, webseed, ip_cache, blocklist, mime_types, tests/net_test, tests/web_test, tests/web_utils_test, tests/ip_cache_test, tests/blocklist_test |
| A11 dht-udp | `review/dht-udp.md` | tr_dht, tr_udp, tr_lpd, tr_utp, port_forwarding, port_forwarding_natpmp, port_forwarding_upnp, timer, timer_ev, utils_ev, tests/dht_test, tests/lpd_test, tests/timer_test |
| A12 core-utils | `review/core-utils.md` | utils, log, error, error_types, crypto_utils, crypto_utils_fallback, crypto_utils_openssl, clients, bitfield, history, lru_cache, observable, platform, subprocess, subprocess_posix, tr_arc4, bin/subprocess-test, tests/utils_test, tests/crypto_test, tests/bitfield_test, tests/clients_test, tests/platform_test, tests/subprocess_test, tests/subprocess_test_program, tests/history_test, tests/error_test |
| A13 shim-core | `review/shim-core.md` | shim/**, transmission, lib, version, tr_getopt, tr_strbuf, tr_macros, tr_popcount, tr_assert, macro_probe_a, macro_probe_b, tests/test_fixtures, tests/mod, tests/shim_demo, tests/getopt_test, tests/strbuf_test, tests/phase4_regress, tests/phase5_regress, tests/phase6_regress, tests/p6_u16_regress, tests/p6_ue_regress; plus `crates/libtransmission/tests/**` |
| A14 utils-daemon | `review/utils-daemon.md` | `crates/utils/**`, `crates/daemon/**` |
| A15 tools-sys-infra | `review/tools-sys-infra.md` | `crates/tr-*-sys/**`, `tools/**`, `docker/**`, `scripts/**`, `ci-logs/u10c/*` (the T178 bundle) |
| A16 ledger sweep | `review/ledger-bugs.md` | `UPSTREAM_BUGS.md`, `docs/phase6/U0-ub-triage.md`, `DECISIONS.md` (all D-*), `DEVIATIONS.md`: every bug knowingly left in (LEAVE, kept by decision, faithful translation, premise-wrong) |

Any inventory file not named above belongs to the area of its nearest module; the consolidator checks that every `docs/audit/files/**` file was read by some area (`docs/audit/review/*.md` each lists the finding files it covered).
