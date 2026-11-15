# Wave 5 split points (P2W5 P0S)

Split points for the 14 upstream files of Wave 5 (tag 4.1.4, `upstream/libtransmission/`). Format follows `docs/phase2/w4-plan.md` §4 and RULEBOOK §1.4. Line counts are `wc -l`; ranges are inclusive. Scope: this file only; nothing compiled, no cargo run.

Method: column-0 declarations (`.cc`) and blank-line-preceded member starts (`.h`) were found with awk/grep. A script then checked every cut: it is a blank line between items (a comment block that belongs to the next item moves to that item's part), the brace depth at the cut matches the enclosing namespace or class, and no `#if` block crosses a cut. Anchors below come from the same scan (`name (:line)`, `name` is the last identifier before `(`, or the class, struct, enum or namespace name). Header anchors are capped at 25 per part; grep the range for the full member list.

## Rules applied

- Part size: at most 450 lines. One exception, flag 1.
- Small files that fit in one part stay whole: `torrent-ctor.h`, `torrent-ctor.cc`, `tr-udp.cc`, `resume.h`, `rpcimpl.h`, `rpc-server.h`.
- Names: `<module>.<h|cc>.<NN>`; `<module>` is the upstream file stem with hyphens kept. Header parts and `.cc` parts are separate parts. Part `.01` of each `.cc` holds the includes.
- Cuts only at top-level declarations (`.cc`) or class-member boundaries (`.h`). Never inside a function, an enum, or an initializer list. Some namespaces span parts (for example the anonymous namespace of `resume.cc` opens at `:41` and closes at `:1054`); reassembly restores them, and each part's `line-check` scaffold must open the namespace it lies in.
- Reassembly: `cat` in NN order, then `line-check` (D-051). The `};` of `struct tr_torrent` (torrent.h:1439) is in `torrent.h.04`, and the `};` of `struct tr_session` (session.h:1509) is in `session.h.04`; those parts emit the struct, earlier parts only tag fields (§1.4).
- DEV ids are per module. Header parts take 001-049, 050-099, and so on. `.cc` parts start at 100 in steps of 50. Deviation: `torrent.h` and `session.h` have four header parts each (ids 001-199), so their `.cc` parts start at 200; this keeps ids unique inside each module.
- Run first (D-090): every header part, and every `.cc` part that defines a class, struct, enum or type alias at column 0. Read as a conservative reading of D-090 (it also covers parts whose types are used only inside the part). These parts are marked **run first** below.

## Flags for the owner

1. `rpcimpl.cc.06` (`2056-2649`, 594 lines) is over the 500 hard max by 94 lines. It is one top-level function, `session_accessors` (`:2056`, closing `}` at `:2648`), which builds a static map inside one body. It cannot be cut under the rules. Options: (a) waive the max for this part, since w4-plan §4 records that haiku handled 870 lines (D-053) and 594 is within that; (b) amend §1.4 for single-function parts. Recommendation: (a).

## Order

1. Run first, in any order: all 12 header parts and the eight run-first `.cc` parts (`announcer-http.cc.01`, `announcer-http.cc.02`, `resume.cc.01`, `session.cc.02`, `rpcimpl.cc.01`, `rpcimpl.cc.05`, `rpcimpl.cc.07`, `rpc-server.cc.01`).
2. Then the other `.cc` parts in NN order within each module, each after its earlier parts (D-090). Modules depend on each other only through headers, so the modules can run in parallel after step 1.

Dependencies: each `.cc` part lists the header parts it needs and the earlier parts of the same module whose names it uses. The name lists come from a whole-word scan for names defined in earlier parts. They are a guide, not a symbol table; translators read the notes of the earlier parts. `announcer-http.cc` declares nothing in a header inside this wave; its includes must be checked by the translator.

## Summary

| module | upstream lines | h parts | cc parts | run first | largest part |
|---|---:|---:|---:|---:|---:|
| `torrent-ctor.h` | 265 | 1 | - | 1 | 265 |
| `torrent-ctor.cc` | 212 | - | 1 | 0 | 212 |
| `tr-udp.cc` | 324 | - | 1 | 0 | 324 |
| `announcer-http.cc` | 680 | - | 2 | 2 | 356 |
| `resume.h` | 56 | 1 | - | 1 | 56 |
| `resume.cc` | 1,126 | - | 3 | 1 | 414 |
| `torrent.h` | 1,453 | 4 | - | 4 | 439 |
| `torrent.cc` | 2,718 | - | 7 | 0 | 418 |
| `session.h` | 1,509 | 4 | - | 4 | 435 |
| `session.cc` | 2,321 | - | 6 | 1 | 442 |
| `rpcimpl.h` | 55 | 1 | - | 1 | 55 |
| `rpcimpl.cc` | 2,986 | - | 7 | 3 | 594 (flag 1) |
| `rpc-server.h` | 212 | 1 | - | 1 | 212 |
| `rpc-server.cc` | 1,045 | - | 3 | 1 | 401 |
| **total** | **14,962** | **12** | **30** | **20** | |

Total: 42 parts (12 header, 30 `.cc`); 20 run first.

## Parts by module

### `torrent-ctor.h` (265 lines, 1 part)

- **`torrent-ctor.h.01`** `1-265` (265 lines), DEV 001-049; **run first**.
  - anchors: tr_error (:25), tr_ctor (:29), session (:34), set_metainfo_from_file (:41), torrent_filename (:43), set_metainfo (:48), set_metainfo_from_magnet_link (:55), metainfo (:62), steal_metainfo (:67), save (:74), set_files_wanted (:78), init_torrent_wanted (:84), set_file_priorities (:88), init_torrent_priorities (:106), bandwidth_priority (:110), set_bandwidth_priority (:115), download_dir (:125), set_download_dir (:130), incomplete_dir (:137), set_incomplete_dir (:142), labels (:149), set_labels (:154), paused (:161), set_paused (:166), peer_limit (:173) … (+9 more; grep the range)

### `torrent-ctor.cc` (212 lines, 1 part)

- **`torrent-ctor.cc.01`** `1-212` (212 lines), DEV 100-149.
  - needs: header torrent-ctor.h.01.
  - anchors: tr_ctor (:14), set_metainfo_from_file (:23), save (:45), init_torrent_priorities (:62), init_torrent_wanted (:69), tr_ctorNew (:77), tr_ctorFree (:82), tr_ctorSetMetainfoFromFile (:87), tr_ctorSetMetainfo (:92), tr_ctorSetMetainfoFromMagnetLink (:98), tr_ctorGetSourceFile (:104), tr_ctorSetFilePriorities (:109), tr_ctorSetFilesWanted (:118), tr_ctorSetDeleteSource (:123), tr_ctorGetDeleteSource (:128), tr_ctorSetPaused (:143), tr_ctorSetPeerLimit (:148), tr_ctorSetDownloadDir (:153), tr_ctorSetIncompleteDir (:158), tr_ctorGetPeerLimit (:163), tr_ctorGetPaused (:178), tr_ctorGetDownloadDir (:193), tr_ctorGetMetainfo (:208)

### `tr-udp.cc` (324 lines, 1 part)

- **`tr-udp.cc.01`** `1-324` (324 lines), DEV 100-149.
  - needs: header session.h.01-04 (declares tr_udp_core, :358).
  - anchors: set_socket_buffers (:33), event_callback (:86), tr_udp_core (:161), ~tr_udp_core (:269), sendto (:288)

### `announcer-http.cc` (680 lines, 2 parts)

- **`announcer-http.cc.01`** `1-324` (324 lines), DEV 100-149; **run first**.
  - anchors: verboseLog (:48), announce_helpers (:80), get_event_string (:82), http_announce_data (:87), handleAnnounceResponse (:108), onAnnounceDone (:145), announce_url_new (:184), format_ip_arg (:253), tr_tracker_http_announce (:261)

- **`announcer-http.cc.02`** `325-680` (356 lines), DEV 150-199; **run first**.
  - needs: earlier part `announcer-http.cc.01` for verboseLog.
  - anchors: tr_announcerParseHttpAnnounceResponse (:325), scrape_helpers (:466), scrape_data (:468), onScrapeDone (:501), scrape_url_new (:527), tr_tracker_http_scrape (:542), tr_announcerParseHttpScrapeResponse (:566)

### `resume.h` (56 lines, 1 part)

- **`resume.h.01`** `1-56` (56 lines), DEV 001-049; **run first**.
  - anchors: load (:52), save (:54)

### `resume.cc` (1,126 lines, 3 parts)

- **`resume.cc.01`** `1-414` (414 lines), DEV 100-149; **run first**.
  - needs: header resume.h.01.
  - anchors: FileListAlignment (:48), file_list_alignment (:55), file_has_list_entry (:90), save_peers (:100), add_peers (:113), load_peers (:120), save_labels (:143), load_labels (:155), save_group (:179), load_group (:184), save_dnd (:197), load_dnd (:209), save_file_priorities (:253), load_file_priorities (:265), save_single_speed_limit (:301), save_speed_limits (:310), save_ratio_limits (:316), save_idle_limits (:324), load_single_speed_limit (:332), load_speed_limits (:354), load_ratio_limits (:373), load_idle_limits (:394)

- **`resume.cc.02`** `415-745` (331 lines), DEV 150-199.
  - needs: header resume.h.01; earlier part `resume.cc.01` for FileListAlignment, file_has_list_entry, file_list_alignment.
  - anchors: save_name (:417), load_name (:422), save_filenames (:443), load_filenames (:455), bitfield_to_raw (:526), raw_to_bitfield (:541), save_progress (:557), load_progress (:601)

- **`resume.cc.03`** `746-1126` (381 lines), DEV 200-249.
  - needs: header resume.h.01; earlier parts `resume.cc.01`, `resume.cc.02` for load_dnd, load_file_priorities, load_filenames, load_group, load_idle_limits, load_labels, load_name, load_peers, load_progress, load_ratio_limits.
  - anchors: load_from_file (:748), set_from_ctor (:980), use_mandatory_fields (:1037), use_fallback_fields (:1046), load (:1056), save (:1071)

### `torrent.h` (1,453 lines, 4 parts)

- **`torrent.h.01`** `1-367` (367 lines), DEV 001-049; **run first**.
  - anchors: tr_ctor (:43), tr_torrentFreeInSessionThread (:51), tr_torrentChangeMyPort (:55), RenameTest_multifileTorrent_Test (:60), ResumeHelper (:70), CumulativeCount (:106), VerifyMediator (:150), tr_torrent (:175), set_location (:181), rename_path (:183), set_metainfo (:194), unique_lock (:196), save_resume_file (:201), started_recently (:203), bandwidth (:210), bandwidth (:215), set_speed_limit (:220), use_speed_limit (:228), speed_limit (:236), uses_session_limits (:241), uses_speed_limit (:246), block_info (:253), block_count (:258), block_span_for_file (:303), left_until_done (:307) … (+11 more; grep the range)

- **`torrent.h.02`** `368-796` (429 lines), DEV 050-099; **run first**.
  - needs: `torrent.h.01` (class head, nested types).
  - anchors: has_total (:368), create_piece_bitfield (:373), is_done (:378), is_seed (:383), is_partial_seed (:388), amount_done_bins (:393), piece_span_for_file (:400), file_offset (:405), piece_is_wanted (:412), file_is_wanted (:417), init_files_wanted (:422), set_files_wanted (:427), piece_priority (:434), set_file_priorities (:439), set_file_priority (:441), current_dir (:448), download_dir (:453), incomplete_dir (:458), metainfo (:465), files (:472), file_count (:477), file_subpath (:482), file_size (:487), set_file_subpath (:492), find_file (:497) … (+54 more; grep the range)

- **`torrent.h.03`** `797-1235` (439 lines), DEV 100-149; **run first**.
  - needs: `torrent.h.01` (class head, nested types); earlier parts torrent.h.02.
  - anchors: is_running (:797), is_stopping (:802), stop_soon (:807), start (:812), has_changed_since (:814), set_bandwidth_group (:819), get_priority (:821), bandwidth_group (:826), peer_limit (:831), set_peer_limit (:836), set_idle_limit_mode (:847), idle_limit_mode (:858), set_idle_limit_minutes (:863), idle_limit_minutes (:872), idle_seconds (:877), set_seed_ratio_mode (:894), seed_ratio_mode (:905), set_seed_ratio (:910), seed_ratio (:919), effective_seed_ratio (:924), do_idle_work (:943), announce_key (:957), peer_id (:962), on_block_received (:967), error (:969) … (+15 more; grep the range)

- **`torrent.h.04`** `1236-1453` (218 lines), DEV 150-199; **run first**.
  - needs: `torrent.h.01` (class head, nested types); earlier parts torrent.h.02, torrent.h.03.
  - anchors: set_files_wanted (:1236), set_verify_state (:1251), verify_progress (:1253), on_announce_list_changed (:1264), byte_span_for_file (:1266), use_metainfo_from_file (:1271), set_has_piece (:1275), bump_date_changed (:1280), mark_changed (:1285), bump_date_edited (:1287), mark_edited (:1292), set_dirty (:1294), is_dirty (:1299), init (:1304), on_metainfo_updated (:1306), create_empty_files (:1314), use_new_metainfo (:1317), update_file_path (:1319), set_location_in_session_thread (:1321), rename_path_in_session_thread (:1323), start_in_session_thread (:1329), stop_now (:1331), is_new_torrent_a_seed (:1333), tr_isTorrent (:1443)

### `torrent.cc` (2,718 lines, 7 parts)

- **`torrent.cc.01`** `1-397` (397 lines), DEV 200-249.
  - needs: header torrent.h.01-04.
  - anchors: tr_ctor (:49), set_tracker_warning (:81), set_tracker_error (:88), set_local_error (:95), clear (:102), clear_if_tracker (:109), tr_torrentName (:119), tr_torrentId (:124), tr_torrentFindFromId (:129), tr_torrentFindFromMetainfo (:134), tr_torrentFindFromMagnetLink (:144), tr_torrentSetMetainfoFromFile (:149), did_files_disappear (:177), set_local_error_if_files_disappeared (:183), tr_torrentGetSeedRatioBytes (:200), tr_torrentIsSeedRatioDone (:228), tr_torrentSetSpeedLimit_KBps (:237), tr_torrentGetSpeedLimit_KBps (:244), tr_torrentUseSpeedLimit (:252), tr_torrentUsesSpeedLimit (:260), tr_torrentUseSessionLimits (:267), tr_torrentUsesSessionLimits (:279), tr_torrentSetRatioMode (:288), tr_torrentGetRatioMode (:295), tr_torrentSetRatioLimit (:302), tr_torrentGetRatioLimit (:309), tr_torrentGetSeedRatio (:316), tr_torrentSetIdleMode (:332), tr_torrentGetIdleMode (:339), tr_torrentSetIdleLimit (:346), tr_torrentGetIdleLimit (:353), script_helpers (:362), build_labels_string (:364), buildTrackersString (:381)

- **`torrent.cc.02`** `398-815` (418 lines), DEV 250-299.
  - needs: header torrent.h.01-04; earlier part `torrent.cc.01` for buildTrackersString, build_labels_string, script_helpers, set_local_error_if_files_disappeared, tr_torrentId, tr_torrentIsSeedRatioDone.
  - anchors: torrentCallScript (:398), callScriptIfEnabled (:448), stop_if_seed_limit_reached (:464), tr_torrentGetQueuePosition (:496), tr_torrentSetQueuePosition (:501), tr_torrentsQueueMoveTop (:508), tr_torrentsQueueMoveUp (:518), tr_torrentsQueueMoveDown (:536), tr_torrentsQueueMoveBottom (:556), start_stop_helpers (:570), torrentShouldQueue (:572), removeTorrentFile (:579), freeTorrent (:584), start (:610), start_in_session_thread (:665), stop_now (:697), tr_torrentRemoveInSessionThread (:730), tr_torrentStop (:766), tr_torrentRemove (:780), tr_torrentFreeInSessionThread (:791)

- **`torrent.cc.03`** `816-1232` (417 lines), DEV 300-349.
  - needs: header torrent.h.01-04; earlier parts `torrent.cc.01`, `torrent.cc.02` for callScriptIfEnabled, set_local_error_if_files_disappeared, tr_torrentStop, tr_torrentUseSessionLimits.
  - anchors: is_new_torrent_a_seed (:819), on_metainfo_updated (:858), on_metainfo_completed (:869), init (:900), set_metainfo (:1052), tr_torrentNew (:1067), set_location_in_session_thread (:1099), location_helpers (:1150), buildSearchPathArray (:1152), set_location (:1171), tr_torrentSetLocation (:1182), find_file (:1191), has_any_local_data (:1200), tr_torrentSetDownloadDir (:1209), tr_torrentGetDownloadDir (:1219), tr_torrentGetCurrentDir (:1226)

- **`torrent.cc.04`** `1233-1650` (418 lines), DEV 350-399.
  - needs: header torrent.h.01-04; earlier parts `torrent.cc.01`, `torrent.cc.02`, `torrent.cc.03` for did_files_disappear, find_file, stop_now, tr_torrentGetSeedRatioBytes.
  - anchors: tr_torrentChangeMyPort (:1233), manual_update_helpers (:1247), torrentManualUpdateImpl (:1249), tr_torrentManualUpdate (:1261), tr_torrentCanManualUpdate (:1270), stats (:1277), tr_torrentStat (:1406), tr_torrentFile (:1416), tr_torrentFileCount (:1435), tr_torrentWebseed (:1442), tr_torrentWebseedCount (:1449), tr_torrentTracker (:1456), tr_torrentTrackerCount (:1463), tr_torrentView (:1470), tr_torrentFilename (:1490), tr_torrentFilenameToBuf (:1497), tr_torrentPeers (:1506), tr_torrentPeersFree (:1513), tr_torrentAvailability (:1518), tr_torrentAmountFinished (:1528), tr_torrentStart (:1537), tr_torrentStartNow (:1545), tr_torrentVerify (:1555), set_verify_state (:1594), metainfo (:1603), find_file (:1608), update_file_path (:1618)

- **`torrent.cc.05`** `1651-2068` (418 lines), DEV 400-449.
  - needs: header torrent.h.01-04; earlier parts `torrent.cc.01`, `torrent.cc.02`, `torrent.cc.03`, `torrent.cc.04` for callScriptIfEnabled, find_file, set_location, set_verify_state, tr_torrentVerify, update_file_path.
  - anchors: on_verify_queued (:1651), on_verify_started (:1657), on_piece_checked (:1664), on_verify_done (:1678), save_resume_file (:1730), completeness_helpers (:1747), get_completion_string (:1749), create_empty_files (:1771), recheck_completeness (:1808), tr_torrentSetFileDLs (:1872), set_labels (:1881), set_bandwidth_group (:1900), tr_torrentGetPriority (:1922), tr_torrentSetPriority (:1929), tr_torrentSetPeerLimit (:1944), tr_torrentGetPeerLimit (:1951), block_span_for_file (:1960), set_file_priorities (:1980), check_piece (:1994), set_announce_list (:2003), set_announce_list (:2009), on_announce_list_changed (:2047)

- **`torrent.cc.06`** `2069-2454` (386 lines), DEV 450-499.
  - needs: header torrent.h.01-04; earlier parts `torrent.cc.01`, `torrent.cc.02`, `torrent.cc.03`, `torrent.cc.04`, `torrent.cc.05` for check_piece, clear_if_tracker, find_file, is_new_torrent_a_seed, recheck_completeness, set_announce_list, set_local_error_if_files_disappeared, set_tracker_error, set_tracker_warning, tr_torrentVerify.
  - anchors: on_tracker_response (:2069), tr_torrentSetTrackerList (:2106), tr_torrentGetTrackerList (:2113), tr_torrentGetTrackerListToBuf (:2120), tr_torrentGetBytesLeftToAllocate (:2129), primary_mime_type (:2157), on_file_completed (:2164), on_piece_completed (:2179), on_piece_failed (:2203), on_block_received (:2214), tr_torrentFindFile (:2252), tr_torrentFindFileToBuf (:2260), set_download_dir (:2265), refresh_current_dir (:2292), rename_helpers (:2320), renameArgsAreValid (:2322), renameFindAffectedFiles (:2352), renamePath (:2370), renameTorrentFileString (:2410)

- **`torrent.cc.07`** `2455-2718` (264 lines), DEV 500-549.
  - needs: header torrent.h.01-04; earlier parts `torrent.cc.01`, `torrent.cc.02`, `torrent.cc.03`, `torrent.cc.04`, `torrent.cc.05`, `torrent.cc.06` for check_piece, find_file, renameArgsAreValid, renameFindAffectedFiles, renamePath, renameTorrentFileString, rename_helpers, set_file_priorities.
  - anchors: rename_path_in_session_thread (:2455), rename_path (:2506), tr_torrentRenamePath (:2517), tr_torrentSetFilePriorities (:2534), tr_torrentHasMetadata (:2545), mark_edited (:2552), mark_changed (:2559), ensure_piece_is_checked (:2564), checked_pieces (:2583), load_checked_pieces (:2588), blocks (:2614), load_blocks (:2619), date_active (:2626), date_added (:2633), load_date_added (:2638), date_done (:2645), load_date_done (:2650), seconds_downloading (:2657), load_seconds_downloading_before_current_start (:2662), seconds_seeding (:2669), load_seconds_seeding_before_current_start (:2674), load_download_dir (:2681), load_incomplete_dir (:2691), load_start_when_stable (:2703), start_when_stable (:2708), file_mtimes (:2715)

### `session.h` (1,509 lines, 4 parts)

- **`session.h.01`** `1-389` (389 lines), DEV 001-049; **run first**.
  - anchors: tr_peerIdInit (:73), tr_peer_socket (:75), SessionTest (:84), AltSpeedMediator (:119), AnnouncerUdpMediator (:137), DhtMediator (:166), PortForwardingMediator (:201), QueueMediator (:242), WebMediator (:261), LpdMediator (:283), IPCacheMediator (:321), tr_udp_core (:358)

- **`session.h.02`** `390-824` (435 lines), DEV 050-099; **run first**.
  - needs: `session.h.01` (class head, nested types).
  - anchors: tr_session (:562), sessionId (:564), timerMaker (:569), am_in_session_thread (:574), event_base (:591), torrents (:596), torrents (:601), torrent_queue (:606), torrent_queue (:611), unique_lock (:616), settings (:621), configDir (:628), configDirLockStatus (:633), configDirIsContended (:638), mayWriteConfigDir (:648), torrentDir (:653), resumeDir (:658), downloadDir (:663), setDownloadDir (:668), defaultTrackersStr (:676), defaultTrackers (:681), setDefaultTrackers (:686), incompleteDir (:690), setIncompleteDir (:695), useIncompleteDir (:700) … (+24 more; grep the range)

- **`session.h.03`** `825-1202` (378 lines), DEV 100-149; **run first**.
  - needs: `session.h.01` (class head, nested types); earlier parts session.h.02.
  - anchors: announceIP (:827), useAnnounceIP (:832), useAnnounceIP (:837), setQueueStartCallback (:846), setIdleLimitHitCallback (:852), onIdleLimitHit (:858), setRatioLimitHitCallback (:866), onRatioLimitHit (:872), setMetadataCallback (:880), onMetadataCompleted (:886), setTorrentCompletenessCallback (:894), onTorrentCompletenessChanged (:900), stats (:910), stats (:915), add_uploaded (:920), add_downloaded (:925), add_file_created (:930), localPeerPort (:937), udpPort (:942), advertisedPeerPort (:954), queueEnabled (:959), queueSize (:964), queueStalledEnabled (:969), queueStalledMinutes (:974), uploadSlotsPerTorrent (:979) … (+42 more; grep the range)

- **`session.h.04`** `1203-1509` (307 lines), DEV 150-199; **run first**.
  - needs: `session.h.01` (class head, nested types); earlier parts session.h.02, session.h.03.
  - anchors: scriptFilename (:1219), update_bandwidth (:1234), randomPort (:1236), onAdvertisedPeerPortChanged (:1238), init_data (:1240), closeImplPart1 (:1245), on_now_timer (:1248), onIncomingPeerConnection (:1252), tr_blocklistExists (:1256), ScriptInfo (:1329), time (:1405), struct_utp_context (:1448), void (:1468), create (:1484), create (:1487)

### `session.cc` (2,321 lines, 6 parts)

- **`session.cc.01`** `1-390` (390 lines), DEV 200-249.
  - needs: header session.h.01-04.
  - anchors: tr_ctor (:63), bandwidth_group_helpers (:70), bandwidthGroupRead (:74), bandwidthGroupWrite (:136), update_bandwidth (:160), randomPort (:173), tr_peerIdInit (:185), torrents_allowing_dht (:213), torrent_info_hash (:230), add_pex (:240), store_filename (:250), onPeerFound (:258), torrents (:280), setNextAnnounceTime (:296), cookieFile (:309), userAgent (:321), bind_address_V4 (:326), bind_address_V6 (:336), clamp (:346), proxyUrl (:354), run (:359), now (:364), tr_sessionFetch (:369), tr_sessionGetEncryption (:376), tr_sessionSetEncryption (:383)

- **`session.cc.02`** `391-783` (393 lines), DEV 250-299; **run first**.
  - needs: header session.h.01-04; earlier part `session.cc.01` for bandwidthGroupRead, bandwidthGroupWrite, bandwidth_group_helpers.
  - anchors: onIncomingPeerConnection (:393), BoundSocket (:405), ~BoundSocket (:428), bind_address (:439), tr_sessionLock (:464), tr_sessionGetDefaultSettings (:471), tr_sessionGetSettings (:495), tr_sessionLoadSettings (:505), tr_sessionSaveSettings (:529), tr_session (:566), tr_sessionInit (:582), on_now_timer (:619), queue_helpers (:640), get_next_queued_torrents (:642), count_queue_free_slots (:665), on_queue_timer (:710), on_save_timer (:738), initImpl (:754)

- **`session.cc.03`** `784-1225` (442 lines), DEV 300-349.
  - needs: header session.h.01-04; earlier parts `session.cc.01`, `session.cc.02` for onIncomingPeerConnection, randomPort, update_bandwidth.
  - anchors: setSettings (:784), setSettings (:796), tr_sessionSet (:924), fixup_from_preferred_transports (:940), fixup_to_preferred_transports (:960), tr_sessionSetDownloadDir (:991), tr_sessionGetDownloadDir (:998), tr_sessionGetConfigDir (:1005), tr_sessionConfigDirIsContended (:1012), tr_sessionSetIncompleteFileNamingEnabled (:1021), tr_sessionIsIncompleteFileNamingEnabled (:1028), tr_sessionSetIncompleteDir (:1037), tr_sessionGetIncompleteDir (:1044), tr_sessionSetIncompleteDirEnabled (:1051), tr_sessionIsIncompleteDirEnabled (:1058), tr_sessionSetPeerPort (:1067), tr_sessionGetPeerPort (:1083), tr_sessionSetPeerPortRandom (:1088), tr_sessionSetPeerPortRandomOnStart (:1095), tr_sessionGetPeerPortRandomOnStart (:1102), tr_sessionGetPortForwarding (:1109), onAdvertisedPeerPortChanged (:1116), tr_sessionSetRatioLimited (:1126), tr_sessionSetRatioLimit (:1133), tr_sessionIsRatioLimited (:1140), tr_sessionGetRatioLimit (:1147), tr_sessionSetIdleLimited (:1156), tr_sessionSetIdleLimit (:1163), tr_sessionIsIdleLimited (:1170), tr_sessionGetIdleLimit (:1177), active_speed_limit (:1186), time (:1201), is_active_changed (:1206)

- **`session.cc.04`** `1226-1641` (416 lines), DEV 350-399.
  - needs: header session.h.01-04; earlier parts `session.cc.01`, `session.cc.02`, `session.cc.03` for update_bandwidth.
  - anchors: tr_sessionSetSpeedLimit_KBps (:1228), tr_sessionGetSpeedLimit_KBps (:1236), tr_sessionLimitSpeed (:1244), tr_sessionIsSpeedLimited (:1261), tr_sessionSetAltSpeed_KBps (:1271), tr_sessionGetAltSpeed_KBps (:1280), tr_sessionUseAltSpeedTime (:1288), tr_sessionUsesAltSpeedTime (:1295), tr_sessionSetAltSpeedBegin (:1302), tr_sessionGetAltSpeedBegin (:1309), tr_sessionSetAltSpeedEnd (:1315), tr_sessionGetAltSpeedEnd (:1322), tr_sessionSetAltSpeedDay (:1329), tr_sessionGetAltSpeedDay (:1336), tr_sessionUseAltSpeed (:1343), tr_sessionUsesAltSpeed (:1348), tr_sessionSetAltSpeedFunc (:1355), tr_sessionSetPeerLimit (:1365), tr_sessionGetPeerLimit (:1372), tr_sessionSetPeerLimitPerTorrent (:1379), tr_sessionGetPeerLimitPerTorrent (:1386), tr_sessionSetPaused (:1395), tr_sessionGetPaused (:1402), tr_sessionSetDeleteSource (:1409), tr_sessionGetRawSpeed_KBps (:1418), closeImplPart1 (:1428), closeImplPart2 (:1490), tr_sessionClose (:1518), load_torrents_helpers (:1538), get_remaining_files (:1540), session_load_torrents (:1565), tr_sessionLoadTorrents (:1615), tr_sessionGetAllTorrents (:1629)

- **`session.cc.05`** `1642-2043` (402 lines), DEV 400-449.
  - needs: header session.h.01-04; earlier parts `session.cc.01`, `session.cc.02`, `session.cc.03`, `session.cc.04` for fixup_to_preferred_transports, setSettings.
  - anchors: tr_sessionSetPexEnabled (:1644), tr_sessionIsPexEnabled (:1651), tr_sessionIsDHTEnabled (:1658), tr_sessionSetDHTEnabled (:1665), allowsUTP (:1683), tr_sessionIsUTPEnabled (:1692), tr_sessionSetUTPEnabled (:1699), tr_sessionSetLPDEnabled (:1718), tr_sessionIsLPDEnabled (:1734), tr_sessionSetCacheLimit_MB (:1743), tr_sessionGetCacheLimit_MB (:1751), tr_sessionSetCompleteVerifyEnabled (:1760), setDefaultTrackers (:1769), tr_sessionSetDefaultTrackers (:1789), getBandwidthGroup (:1798), tr_sessionSetPortForwardingEnabled (:1816), tr_sessionIsPortForwardingEnabled (:1826), tr_sessionReloadBlocklists (:1835), tr_blocklistGetRuleCount (:1840), tr_blocklistIsEnabled (:1847), tr_blocklistSetEnabled (:1854), tr_blocklistExists (:1861), tr_blocklistSetContent (:1868), tr_blocklistSetURL (:1874), tr_blocklistGetURL (:1879), setRpcWhitelist (:1886), useRpcWhitelist (:1891), useRpcWhitelist (:1896), tr_sessionSetRPCEnabled (:1901), tr_sessionIsRPCEnabled (:1908), tr_sessionSetRPCPort (:1915), tr_sessionGetRPCPort (:1925), tr_sessionSetRPCCallback (:1932), tr_sessionSetRPCWhitelist (:1940), tr_sessionGetRPCWhitelist (:1947), tr_sessionSetRPCWhitelistEnabled (:1954), tr_sessionGetRPCWhitelistEnabled (:1961), tr_sessionSetRPCPassword (:1968), tr_sessionGetRPCPassword (:1975), tr_sessionSetRPCUsername (:1982), tr_sessionGetRPCUsername (:1989), tr_sessionSetRPCPasswordEnabled (:1996), tr_sessionIsRPCPasswordEnabled (:2003), tr_sessionSetScriptEnabled (:2012), tr_sessionIsScriptEnabled (:2020), tr_sessionSetScript (:2028), tr_sessionGetScript (:2036)

- **`session.cc.06`** `2044-2321` (278 lines), DEV 450-499.
  - needs: header session.h.01-04; earlier parts `session.cc.01`, `session.cc.02`, `session.cc.03`, `session.cc.04`, `session.cc.05` for on_now_timer, on_queue_timer, on_save_timer, tr_sessionConfigDirIsContended.
  - anchors: tr_sessionSetQueueSize (:2046), tr_sessionGetQueueSize (:2061), tr_sessionSetQueueEnabled (:2069), tr_sessionGetQueueEnabled (:2084), tr_sessionSetQueueStalledMinutes (:2092), tr_sessionSetQueueStalledEnabled (:2100), tr_sessionGetQueueStalledEnabled (:2107), tr_sessionGetQueueStalledMinutes (:2114), tr_sessionSetAntiBruteForceThreshold (:2123), tr_sessionGetAntiBruteForceThreshold (:2131), tr_sessionSetAntiBruteForceEnabled (:2138), tr_sessionGetAntiBruteForceEnabled (:2145), verify_remove (:2154), verify_add (:2162), flush_torrent_files (:2171), close_torrent_files (:2176), close_torrent_file (:2182), tr_sessionSetQueueStartCallback (:2190), tr_sessionSetRatioLimitHitCallback (:2195), tr_sessionSetIdleLimitHitCallback (:2200), tr_sessionSetMetadataCallback (:2205), tr_sessionSetCompletenessCallback (:2210), tr_sessionGetStats (:2215), tr_sessionGetCumulativeStats (:2220), tr_sessionClearStats (:2225), makeResumeDir (:2237), makeTorrentDir (:2248), makeBlocklistDir (:2259), makeConfigDirLock (:2266), tr_session (:2275), addIncoming (:2310), addTorrent (:2315)

### `rpcimpl.h` (55 lines, 1 part)

- **`rpcimpl.h.01`** `1-55` (55 lines), DEV 001-049; **run first**.
  - anchors: tr_session (:11), RPC_VERSION_VARS (:18), JsonRpc (:22), Error (:26), to_string (:47), tr_rpc_request_exec (:53), tr_rpc_request_exec (:55)

### `rpcimpl.cc` (2,986 lines, 7 parts)

- **`rpcimpl.cc.01`** `1-450` (450 lines), DEV 100-149; **run first**.
  - needs: header rpcimpl.h.01.
  - anchors: JsonRpc (:54), Error (:57), to_string (:59), build_data (:100), build (:117), is_valid_id (:134), build_response (:155), TrFormat (:186), tr_rpc_idle_data (:197), tr_rpc_idle_done (:208), getTorrents (:236), notifyBatchQueueChange (:292), queueMoveTop (:302), queueMoveUp (:313), queueMoveDown (:324), queueMoveBottom (:335), torrentStart (:346), torrentStartNow (:365), torrentStop (:384), torrentRemove (:401), torrentReannounce (:420), torrentVerify (:437)

- **`rpcimpl.cc.02`** `451-776` (326 lines), DEV 150-199.
  - needs: header rpcimpl.h.01.
  - anchors: make_torrent_field_helpers (:453), make_file_wanted_vec (:455), make_labels_vec (:467), make_file_priorities_vec (:480), make_file_stats_vec (:492), make_bytes_completed_vec (:509), make_file_vec (:522), make_webseed_vec (:541), make_tracker_vec (:552), make_tracker_stats_vec (:571), make_peer_vec (:613), make_peer_counts_map (:648), make_piece_availability_vec (:662), make_piece_bitfield (:674), isSupportedTorrentGetField (:686)

- **`rpcimpl.cc.03`** `777-1226` (450 lines), DEV 200-249.
  - needs: header rpcimpl.h.01; earlier parts `rpcimpl.cc.01`, `rpcimpl.cc.02` for TrFormat, getTorrents, isSupportedTorrentGetField, make_bytes_completed_vec, make_file_priorities_vec, make_file_stats_vec, make_file_vec, make_file_wanted_vec, make_labels_vec, make_peer_counts_map.
  - anchors: make_torrent_field (:777), make_torrent_info_map (:950), make_torrent_info_vec (:961), make_torrent_info (:973), torrentGet (:983), make_labels (:1056), set_labels (:1088), get_file_indices (:1098), set_file_priorities (:1135), set_sequential_download_from_piece (:1148), set_file_dls (:1163), add_tracker_urls (:1176), replace_trackers (:1200)

- **`rpcimpl.cc.04`** `1227-1644` (418 lines), DEV 250-299.
  - needs: header rpcimpl.h.01; earlier parts `rpcimpl.cc.01`, `rpcimpl.cc.02`, `rpcimpl.cc.03` for add_tracker_urls, getTorrents, replace_trackers, set_file_dls, set_file_priorities, set_labels, set_sequential_download_from_piece, tr_rpc_idle_data, tr_rpc_idle_done.
  - anchors: remove_trackers (:1227), torrentSet (:1251), torrentSetLocation (:1404), torrentRenamePathDone (:1434), torrentRenamePath (:1454), onPortTested (:1477), portTest (:1507), onBlocklistFetched (:1551), blocklistUpdate (:1635)

- **`rpcimpl.cc.05`** `1645-2055` (411 lines), DEV 300-349; **run first**.
  - needs: header rpcimpl.h.01; earlier parts `rpcimpl.cc.01`, `rpcimpl.cc.02`, `rpcimpl.cc.03`, `rpcimpl.cc.04` for TrFormat, make_labels, make_torrent_info, set_file_priorities, set_labels, set_sequential_download_from_piece, tr_rpc_idle_data, tr_rpc_idle_done.
  - anchors: add_torrent_impl (:1647), add_torrent_idle_data (:1681), onMetadataFetched (:1693), isCurlURL (:1724), file_list_from_list (:1731), torrentAdd (:1746), add_strings_from_var (:1887), groupGet (:1904), groupSet (:1936), sessionStats (:1985), values_get_units (:2020)

- **`rpcimpl.cc.06`** `2056-2649` (594 lines), DEV 350-399; **over 450: see flag 1**.
  - needs: header rpcimpl.h.01; earlier parts `rpcimpl.cc.01`, `rpcimpl.cc.02`, `rpcimpl.cc.03`, `rpcimpl.cc.04`, `rpcimpl.cc.05` for values_get_units.
  - anchors: session_accessors (:2056)

- **`rpcimpl.cc.07`** `2650-2986` (337 lines), DEV 400-449; **run first**.
  - needs: header rpcimpl.h.01; earlier parts `rpcimpl.cc.01`, `rpcimpl.cc.02`, `rpcimpl.cc.03`, `rpcimpl.cc.04`, `rpcimpl.cc.05`, `rpcimpl.cc.06` for blocklistUpdate, build_data, build_response, groupGet, groupSet, is_valid_id, portTest, queueMoveBottom, queueMoveDown, queueMoveTop.
  - anchors: get_session_fields (:2650), sessionSet (:2679), sessionGet (:2708), freeSpace (:2729), sessionClose (:2767), noop_response_callback (:2812), tr_rpc_request_exec_impl (:2816), tr_rpc_request_exec_batch (:2927), tr_rpc_request_exec (:2961), tr_rpc_request_exec (:2974)

### `rpc-server.h` (212 lines, 1 part)

- **`rpc-server.h.01`** `1-212` (212 lines), DEV 001-049; **run first**.
  - anchors: tr_rpc_address (:26), tr_rpc_server (:36), tr_rpc_server (:98), tr_rpc_server (:101), load (:106), settings (:108), port (:113), set_port (:118), is_enabled (:120), set_enabled (:125), is_whitelist_enabled (:127), set_whitelist_enabled (:132), whitelist (:137), set_whitelist (:142), username (:144), set_username (:149), is_password_enabled (:151), set_password_enabled (:156), get_salted_password (:158), set_password (:163), is_anti_brute_force_enabled (:165), set_anti_brute_force_enabled (:170), get_anti_brute_force_limit (:172), set_anti_brute_force_limit (:177), void (:182) … (+4 more; grep the range)

### `rpc-server.cc` (1,045 lines, 3 parts)

- **`rpc-server.cc.01`** `1-401` (401 lines), DEV 100-149; **run first**.
  - needs: header rpc-server.h.01.
  - anchors: evbuffer (:53), tr_rpc_address_type (:80), tr_unix_addr (:86), tr_rpc_address (:119), add_clickjacking_prevention_headers (:182), send_simple_response (:189), mimetype_guess (:208), make_response (:232), add_time_header (:274), serve_file (:280), handle_web_client (:308), handle_rpc_from_json (:367), handle_rpc (:388)

- **`rpc-server.cc.02`** `402-722` (321 lines), DEV 150-199.
  - needs: header rpc-server.h.01; earlier part `rpc-server.cc.01` for add_clickjacking_prevention_headers, handle_rpc, handle_web_client, send_simple_response.
  - anchors: is_address_allowed (:402), isIPAddressWithOptionalPort (:425), isHostnameAllowed (:434), test_session_id (:479), is_authorized (:486), handle_request (:511), bindUnixSocket (:657), start_server (:702), rpc_server_start_retry (:704), rpc_server_start_retry_cancel (:717)

- **`rpc-server.cc.03`** `723-1045` (323 lines), DEV 200-249.
  - needs: header rpc-server.h.01; earlier parts `rpc-server.cc.01`, `rpc-server.cc.02` for bindUnixSocket, handle_request, rpc_server_start_retry, rpc_server_start_retry_cancel, start_server, tr_rpc_address.
  - anchors: tr_evhttp_bind_socket (:723), start_server (:775), stop_server (:831), restart_server (:858), parse_whitelist (:867), set_enabled (:887), set_port (:905), set_url (:920), set_whitelist (:926), set_username (:934), set_password (:940), set_password_enabled (:947), get_bind_address (:953), set_anti_brute_force_enabled (:958), tr_rpc_server (:970), load (:979), ~tr_rpc_server (:1042)

