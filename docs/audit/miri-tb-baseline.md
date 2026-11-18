# Miri Tree Borrows baseline (HK-10)

Unit HK-10 (`docs/audit/PLAN-units-hk.md`). Tree Borrows (TB) was run on the Miri list for the first time; this doc compares it with a fresh Stacked Borrows (SB) run on the same code.

## Commands and logs

```
# SB run (default MIRIFLAGS, no MIRI_TREE), worktree target/wt/B02-HK-10, base 38b7456 (port 56da65e code, no source change)
scripts/miri.sh   # modules default list (28 modules); then: scripts/miri.sh remove_test
# TB run
MIRI_TREE=1 scripts/miri.sh <29 modules incl. remove_test>
# TB re-run for the 28 TB-only UB rows (to recover in-crate frames; the first TB run's outputs were overwritten by the SB run)
MIRI_TREE=1 MIRI_ONLY='<28 test names>' scripts/miri.sh peer_mgr_wishlist_test
```

- SB logs: `ci-logs/miri-sb-B02-HK-10.log` (28 modules, rc 1 = 40 FAIL rows not in `docs/audit/miri-allow.txt`; rc file `ci-logs/miri-sb-B02-HK-10.log.rc`) and `ci-logs/miri-sb-B02-HK-10-remove.log` (remove_test, rc 0). The SB table has 280 rows.
- TB log: `ci-logs/miri-tb-B02-HK-10.log` (rc 1: 45 FAIL rows, 4 KNOWN). Frames for the TB-only rows: `ci-logs/miri-tb-B02-HK-10-frames.log` (28 rows, rc 0 for the script's own run; its FAIL lines are the 28 UB rows).
- Per-test TSVs and Miri output are in `target/wt/B02-HK-10/target/linux-nightly/` (`miri-results.tsv` SB, `miri-results-tb.tsv` TB, `miri-out/`); not committed. `miri-results.pre-B02.tsv` (old accumulated SB file) was moved aside and not used.
- Setup not committed: `upstream/` and the Miri build cache copied from main into the worktree (without them the test list is empty).
- Code: both runs on the HK-10 worktree at port code (no source change). `observable.rs` is being rewritten by BUG-46 (track C): its TB rows are expected to change once that lands.

## Summary (280 tests, 29 modules incl. remove_test)

| Class | SB (fresh) | TB (fresh) |
|---|---:|---:|
| clean | 102 | 98 |
| UB | 16 | 32 |
| unsupported | 104 | 116 |
| timeout | 39 | 15 |
| ffi | 10 | 10 |
| ignored | 7 | 7 |
| other | 2 | 2 |

Transitions, SB to TB:

- unsupported to unsupported: 103
- clean to clean: 97
- timeout to UB: 26
- timeout to timeout: 13
- UB to unsupported: 12
- ffi to ffi: 10
- ignored to ignored: 7
- UB to UB: 4
- clean to UB: 2
- clean to timeout: 2
- clean to other: 1
- other to clean: 1
- unsupported to other: 1
- other to unsupported: 1

TB-only UB rows: 28 (SB not UB). Grouped by the first `crates/libtransmission/src` frame in Miri's UB trace (`-` = Miri's printed trace has no in-crate frame):

| In-crate frame (first) | SB class | Rows |
|---|---|---:|
| `crates/libtransmission/src/observable.rs:197:32` | timeout | 13 |
| `-` | timeout | 12 |
| `crates/libtransmission/src/peer_mgr_wishlist.rs:1274:8` | clean | 1 |
| `crates/libtransmission/src/observable.rs:197:32` | clean | 1 |
| `crates/libtransmission/src/peer_mgr_wishlist.rs:1274:8` | timeout | 1 |

The observable.rs site (`observable.rs:197:32`) is the main TB-only site; the TB-only rows that point at `peer_mgr_wishlist.rs:1274:8` are production code.

## Per-test results (SB vs TB)

| Test | SB | TB | TB UB in-crate frame |
|---|---|---|---|
| `announcer_udp_test::AnnouncerUdpTest_canAnnounceDualStack` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_canAnnounceIPv6` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_announceDualStackNoneSuccessful` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_canAnnounceIPv4` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_announceDualStackOnlyIPv6Successful` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_announceDualStackOnlyIPv4Successful` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_canDestructCleanlyEvenWhenBusy` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_canHandleConnectError` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_canHandleScrapeError` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_canInstantiate` | clean | clean | - |
| `announcer_udp_test::AnnouncerUdpTest_canMultiScrape` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_canScrape` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_udp_test::AnnouncerUdpTest_handleMessageReturnsFalseOnInvalidMessage` | UB: trying to retag from <wildcard> for SharedReadWrite permission at  | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_announcesTorrents` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_callsPeriodicPeriodically` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_callsUninitOnDestruct` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_doesNotSaveStateIfSwarmIsBad` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_doesNotSaveStateToAConfigDirAnotherSessionHolds` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_initsWithCorrectSockets` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_loadsStateFromStateFile` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_loadsStateFromStateFileExpiredId` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_pingsAddedNodes` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_savesStateIfSwarmIsGood` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_stopsBootstrappingWhenSwarmHealthIsGoodEnough` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `dht_test::DhtTest_usesBootstrapFile` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `announcer_test::AnnouncerTest_parseHttpAnnounceResponseFailureReason` | clean | clean | - |
| `announcer_test::AnnouncerTest_parseHttpAnnounceResponseNoPeers` | clean | clean | - |
| `announcer_test::AnnouncerTest_parseHttpAnnounceResponsePexCompact` | clean | clean | - |
| `announcer_test::AnnouncerTest_parseHttpScrapeResponseMultiWithMissing` | clean | other (rc=1) | - |
| `announcer_test::AnnouncerTest_parseHttpAnnounceResponsePexList` | clean | clean | - |
| `announcer_test::AnnouncerTest_parseHttpScrapeResponseMulti` | clean | clean | - |
| `announcer_test::AnnouncerTest_parseHttpScrapeResponseMultiWithUnexpected` | clean | clean | - |
| `completion_test::CompletionTest_MagnetLink` | clean | clean | - |
| `completion_test::CompletionTest_countHasBytesInSpan` | clean | clean | - |
| `completion_test::CompletionTest_countMissingBytesInPiece` | clean | clean | - |
| `completion_test::CompletionTest_hasBlock` | clean | clean | - |
| `completion_test::CompletionTest_hasBlocks` | clean | clean | - |
| `completion_test::CompletionTest_hasNone` | clean | clean | - |
| `completion_test::CompletionTest_hasPiece` | clean | clean | - |
| `completion_test::CompletionTest_hasTotalAndValid` | clean | clean | - |
| `completion_test::CompletionTest_leftUntilDone` | clean | clean | - |
| `completion_test::CompletionTest_createPieceBitfield` | clean | clean | - |
| `completion_test::CompletionTest_setBlocks` | clean | clean | - |
| `completion_test::CompletionTest_setHasPiece` | clean | clean | - |
| `lpd_test::LpdTest_DISABLED_CanAnnounceAndRead` | ignored | ignored | - |
| `lpd_test::LpdTest_DISABLED_DoesNotReannounceTooSoon` | ignored | ignored | - |
| `completion_test::CompletionTest_amountDone` | clean | clean | - |
| `lpd_test::LpdTest_DISABLED_canMultiAnnounce` | ignored | ignored | - |
| `completion_test::CompletionTest_percentCompleteAndDone` | clean | clean | - |
| `lpd_test::LpdTest_HelloWorld` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `handshake_test::HandshakeTest_incomingEncrypted` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `handshake_test::HandshakeTest_incomingEncryptedUnknownInfoHash` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `handshake_test::HandshakeTest_incomingPlaintext` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `handshake_test::HandshakeTest_incomingPlaintextUnknownInfoHash` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `handshake_test::HandshakeTest_outgoingEncrypted` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `handshake_test::HandshakeTest_outgoingPlaintext` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `buffer_test::BufferTest_Numbers` | clean | clean | - |
| `buffer_test::BufferTest_startsWithInMultiSegment` | clean | clean | - |
| `buffer_test::BufferTest_startsWithInSingleSegment` | clean | clean | - |
| `clients_test::Client_clientForIdFuzzRegressions` | clean | clean | - |
| `clients_test::Client_phase4_clientForId_equal_range_prefix_pairs` | clean | clean | - |
| `clients_test::Client_clientForId` | clean | clean | - |
| `session_alt_speeds_test::SessionAltSpeedsTest_canActivate` | clean | clean | - |
| `session_alt_speeds_test::SessionAltSpeedsTest_canInstantiate` | clean | clean | - |
| `session_alt_speeds_test::SessionAltSpeedsTest_canSchedule` | ffi: `localtime` | ffi: `localtime` | - |
| `torrent_metainfo_test::TorrentMetainfoTest_AndroidTorrent` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_GetRightStyleWebseedList` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_GetRightStyleWebseedString` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `clients_test::Client_phase6_clientForId_truncates_inside_buffer` | clean | clean | - |
| `torrent_metainfo_test::TorrentMetainfoTest_HoffmanStyleWebseeds` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_bucket` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_ctorSaveContents` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_magnetInfoHash` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_magnetLink` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_p6PieceLengthOutOfRangeIsRejected` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_parseBencFuzz` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_parseBencFuzzRegressions` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_pathKeyTest` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_metainfo_test::TorrentMetainfoTest_piecesKeyTest` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `completion_test::CompletionTest_sizeWhenDone` | timeout | timeout | - |
| `torrent_metainfo_test::TorrentMetainfoTest_utf8Test` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `completion_test::CompletionTest_wantNone` | timeout | timeout | - |
| `makemeta_test::MakemetaTest_announceSingleTracker` | clean | clean | - |
| `makemeta_test::MakemetaTest_announceMultiTracker` | clean | clean | - |
| `makemeta_test::MakemetaTest_anonymizeFalse` | clean | clean | - |
| `makemeta_test::MakemetaTest_anonymizeTrue` | clean | clean | - |
| `makemeta_test::MakemetaTest_comment` | clean | clean | - |
| `makemeta_test::MakemetaTest_isPrivate` | clean | clean | - |
| `makemeta_test::MakemetaTest_nameIsRootSingleFile` | clean | clean | - |
| `makemeta_test::MakemetaTest_nameIsRootMultifile` | clean | clean | - |
| `makemeta_test::MakemetaTest_pieceSize` | clean | clean | - |
| `clients_test::Client_clientForIdFuzz` | timeout | timeout | - |
| `makemeta_test::MakemetaTest_source` | clean | clean | - |
| `makemeta_test::MakemetaTest_webseeds` | clean | clean | - |
| `makemeta_test::MakemetaTest_privateAndSourceHasDifferentInfoHash` | clean | clean | - |
| `makemeta_test::MakemetaTest_singleFile` | clean | clean | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_doesNotRequestPiecesThatAreNotWanted` | clean | clean | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_doesNotRequestBlockAfterBlockCompleted` | timeout | UB: write access through <898678> at alloc53025[0x100] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_doesNotRequestPieceAfterPieceCompleted` | clean | UB: reborrow through <657635> at alloc55471[0x10] is forbidden | crates/libtransmission/src/peer_mgr_wishlist.rs:1274:8 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_doesNotRequestPiecesThatClientHas` | clean | clean | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_doesNotRequestTooManyBlocks` | clean | clean | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_doesNotRequestSameBlockTwice` | clean | UB: write access through <792039> at alloc53194[0x100] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotBadPieceResetsPiece` | timeout | UB: reborrow through <658912> at alloc55896[0x118] is forbidden | crates/libtransmission/src/peer_mgr_wishlist.rs:1274:8 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotBitfieldIncrementsReplication` | timeout | UB: write access through <732286> at alloc53167[0x58] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotBlockResortsPiece` | timeout | UB: write access through <734252> at alloc53098[0x70] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotChokeResetsRequestedBlocks` | timeout | UB: write access through <996366> at alloc53189[0x88] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotHaveAllDoesNotAffectOrder` | timeout | UB: write access through <751342> at alloc53098[0xb8] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `api_compat_test::ApiCompatTest_canConvertBencDataFiles` | clean | timeout | - |
| `api_compat_test::ApiCompatTest_canConvertJsonDataFiles` | clean | timeout | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotHaveIncrementsReplication` | timeout | UB: write access through <835932> at alloc53071[0xa0] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `api_compat_test::ApiCompatTest_canConvertRpc` | timeout | timeout | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotRejectResortsPiece` | timeout | UB: write access through <684190> at alloc53264[0xd0] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_onlyRequestBlocksThePeerHas` | clean | clean | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_peerDisconnectDecrementsReplication` | timeout | UB: write access through <730901> at alloc53007[0x28] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotRejectResetsBlock` | timeout | UB: write access through <1136775> at alloc52989[0xd0] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_sentRequestsResortsPiece` | timeout | UB: write access through <742177> at alloc53180[0x100] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_sentCancelResetsBlocks` | timeout | UB: write access through <1429788> at alloc53468[0xe8] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_sequentialDownloadFromPieceResortsCandidates` | timeout | UB: write access through <1095149> at alloc53058[0x148] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_setFileWantedUpdatesCandidateListAdd` | timeout | UB: read access through <wildcard> at alloc53154[0xc0] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_setFileWantedUpdatesCandidateListAddHad` | timeout | UB: read access through <wildcard> at alloc53355[0xc0] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_setFileWantedUpdatesCandidateListRemove` | timeout | UB: read access through <wildcard> at alloc53219[0xc0] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_settingPriorityResortsCandidates` | timeout | UB: read access through <wildcard> at alloc53359[0x40] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_prefersHighPriorityPieces` | timeout | timeout | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_prefersNearlyCompletePieces` | timeout | timeout | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_settingSequentialDownloadResortsCandidates` | timeout | UB: write access through <756593> at alloc53080[0x148] is forbidden | crates/libtransmission/src/observable.rs:197:32 |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_prefersRarerPieces` | timeout | timeout | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentDeselected2ConsecutivePieces` | timeout | UB: read access through <wildcard> at alloc53303[0xc0] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentDeselectedPiece` | timeout | UB: read access through <wildcard> at alloc53371[0xc0] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_sequentialDownload` | timeout | timeout | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_sequentialDownloadFromPiece` | timeout | timeout | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentGotBadPiece` | timeout | UB: read access through <wildcard> at alloc53353[0x20] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentGot2ConsectutiveBadPieces` | timeout | UB: read access through <wildcard> at alloc53523[0x20] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentGotBadPieceSurroundingCompleted` | timeout | UB: read access through <wildcard> at alloc53634[0x20] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentSelected2ConsecutivePieces` | timeout | UB: read access through <wildcard> at alloc53347[0xc0] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentPreviouslyCompletedPieceCorrupted` | timeout | UB: read access through <wildcard> at alloc53456[0x20] is forbidden | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentSelectedPiece` | timeout | UB: read access through <wildcard> at alloc53456[0xc0] is forbidden | - |
| `peer_msgs_test::PeerMsgs_placeholder` | clean | clean | - |
| `peer_msgs_test::SessionTest_phase4_ltep_handshake_v_is_static_text` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrents_test::TorrentsPieceSpanTest_exposesFilePieceSpan` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrents_test::TorrentsTest_invalidArgsAreLogged` | clean | clean | - |
| `torrents_test::TorrentsTest_rangedLoop` | ffi: `newlocale` | ffi: `newlocale` | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrent` | timeout | timeout | - |
| `torrents_test::TorrentsTest_removedSince` | ffi: `newlocale` | ffi: `newlocale` | - |
| `rpc_test::RpcTest_EmptyRequest` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrents_test::TorrentsTest_simpleTests` | ffi: `newlocale` | ffi: `newlocale` | - |
| `rpc_test::RpcTest_JsonRpcWrongVersion` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_NotArrayOrObject` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_NotificationAsync` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_NotificationSync` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentPartiallyCompleted` | timeout | timeout | - |
| `rpc_test::RpcTest_batch` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentPartiallyCompletedPiece` | timeout | timeout | - |
| `rpc_test::RpcTest_idAsync` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_idSync` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_idWrongType` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentPartiallyWanted` | timeout | timeout | - |
| `rpc_test::RpcTest_sessionGet` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_tagAsyncLegacy` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_tagNoHandler` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_tagNoHandlerLegacy` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_tagSyncLegacy` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::RpcTest_torrentGet` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::free_space_test::RpcTest_DISABLED_wellFormedFreeSpace` | ignored | ignored | - |
| `rpc_test::free_space_test::RpcTest_DISABLED_wellFormedLegacyFreeSpace` | ignored | ignored | - |
| `rpc_test::RpcTest_torrentGetLegacy` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::free_space_test::RpcTest_relativeFreeSpaceError` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rpc_test::free_space_test::RpcTest_relativeFreeSpaceErrorLegacy` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_test::TorrentTest_queueMoveBottom` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_test::TorrentTest_queueMoveDown` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_test::TorrentTest_queueMoveTop` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_test::TorrentTest_queueMoveUp` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_test::TorrentTest_useSessionLimitsAffectsBothDirections` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `torrent_files_test::TorrentFilesTest_add` | clean | clean | - |
| `torrent_files_test::TorrentFilesTest_clear` | clean | clean | - |
| `torrent_files_test::TorrentFilesTest_find` | clean | clean | - |
| `torrent_files_test::TorrentFilesTest_hasAnyLocalData` | clean | clean | - |
| `torrent_queue_test::TorrentQueueTest_addRemoveToFromQueue` | ffi: `newlocale` | ffi: `newlocale` | - |
| `torrent_files_test::TorrentFilesTest_isSubpathPortable` | clean | clean | - |
| `torrent_queue_test::TorrentQueueTest_setQueuePos` | ffi: `newlocale` | ffi: `newlocale` | - |
| `torrent_queue_test::TorrentQueueTest_toFromFile` | ffi: `newlocale` | ffi: `newlocale` | - |
| `torrent_files_test::TorrentFilesTest_mimeTypeVideoMp4` | clean | clean | - |
| `torrent_files_test::TorrentFilesTest_setPath` | clean | clean | - |
| `move_test::IncompleteDir_IncompleteDirTest_incompleteDir_0` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `move_test::IncompleteDir_IncompleteDirTest_incompleteDir_1` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `move_test::IncompleteDir_IncompleteDirTest_incompleteDir_2` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `move_test::MoveTest_setLocation` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `open_files_test::OpenFilesTest_closeFileClosesTheFile` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `open_files_test::OpenFilesTest_closeTorrentClosesTheTorrentFiles` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `open_files_test::OpenFilesTest_closesLeastRecentlyUsedFile` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `open_files_test::OpenFilesTest_createsMissingFileIfWriteRequested` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `open_files_test::OpenFilesTest_getCacheSucceedsIfCached` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `open_files_test::OpenFilesTest_getCachedFailsIfNotCached` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `web_test::WebTest_destroyWhileIdleDoesNotHang` | UB: in-bounds pointer arithmetic failed: attempting to offset pointer  | UB: in-bounds pointer arithmetic failed: attempting to offset pointer  | crates/libtransmission/src/web.rs:1210:77 |
| `open_files_test::OpenFilesTest_getCachedFailsIfWrongPermissions` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `open_files_test::OpenFilesTest_getCachedReturnsTheSameFd` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `open_files_test::OpenFilesTest_getOpensIfNotCached` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `open_files_test::OpenFilesTest_opensInReadOnlyUnlessWritableIsRequested` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `web_test::WebTest_destroyWithTaskInFlightDoesNotHang` | UB: in-bounds pointer arithmetic failed: attempting to offset pointer  | UB: in-bounds pointer arithmetic failed: attempting to offset pointer  | crates/libtransmission/src/web.rs:1210:77 |
| `web_test::WebTest_startShutdownThenDestroyDoesNotHang` | UB: in-bounds pointer arithmetic failed: attempting to offset pointer  | UB: in-bounds pointer arithmetic failed: attempting to offset pointer  | crates/libtransmission/src/web.rs:1210:77 |
| `ip_cache_test::IPCacheTest_bindAddr` | clean | clean | - |
| `ip_cache_test::IPCacheTest_globalSourceIPv4` | clean | clean | - |
| `ip_cache_test::IPCacheTest_globalSourceIPv6` | other (rc=1) | clean | - |
| `ip_cache_test::IPCacheTest_onResponseIPQuery` | UB: not granting access to tag <163561> because that would remove [Uni | UB: reborrow through <158590> at alloc53170[0xcc] is forbidden | crates/libtransmission/src/ip_cache.rs:827:29 |
| `ip_cache_test::IPCacheTest_setGlobalAddr` | clean | clean | - |
| `watchdir_test::WatchDir_WatchDirTest_DISABLED_retry_0` | ignored | ignored | - |
| `watchdir_test::WatchDir_WatchDirTest_DISABLED_retry_1` | ignored | ignored | - |
| `watchdir_test::WatchDir_WatchDirTest_construct_0` | ffi: `inotify_init` | ffi: `inotify_init` | - |
| `watchdir_test::WatchDir_WatchDirTest_construct_1` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `watchdir_test::WatchDir_WatchDirTest_initialScan_0` | ffi: `inotify_init` | ffi: `inotify_init` | - |
| `watchdir_test::WatchDir_WatchDirTest_initialScan_1` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `watchdir_test::WatchDir_WatchDirTest_watch_0` | ffi: `inotify_init` | ffi: `inotify_init` | - |
| `watchdir_test::WatchDir_WatchDirTest_watch_1` | unsupported: calling a function pointer through the FFI boundary | unsupported: calling a function pointer through the FFI boundary | - |
| `torrent_files_test::TorrentFilesTest_mimeType` | clean | clean | - |
| `session_test::SessionTest_claimsAConfigDirItHadToCreate` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_doesNotOwnAConfigDirAnotherSessionHolds` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_doesNotWriteToAConfigDirAnotherSessionHolds` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_getDefaultSettingsIncludesSubmodules` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_honorsSettings` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_loadTorrentsThenMagnets` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_p6BandwidthGroupLimitsSurviveRestart` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_peerId` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_propertiesApi` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_releasesTheConfigDirWhenItCloses` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_savesSettings` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `session_test::SessionTest_sessionId` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `settings_test::SettingsTest_canLoadBools` | clean | clean | - |
| `settings_test::SettingsTest_canInstantiate` | clean | clean | - |
| `settings_test::SettingsTest_canLoadDiffServ` | clean | clean | - |
| `session_test::SessionTest_startsOnAConfigDirItCannotLock` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `settings_test::SettingsTest_canLoadDoubles` | clean | clean | - |
| `settings_test::SettingsTest_canLoadEncryptionMode` | clean | clean | - |
| `settings_test::SettingsTest_canLoadLogLevel` | clean | clean | - |
| `settings_test::SettingsTest_canLoadMode` | clean | clean | - |
| `settings_test::SettingsTest_canLoadNullableString` | clean | clean | - |
| `settings_test::SettingsTest_canLoadPort` | clean | clean | - |
| `settings_test::SettingsTest_canLoadPreallocation` | clean | clean | - |
| `settings_test::SettingsTest_canLoadSizeT` | clean | clean | - |
| `settings_test::SettingsTest_canLoadPreferredTransport` | clean | clean | - |
| `settings_test::SettingsTest_canLoadSleepPerSecondsDuringVerify` | clean | clean | - |
| `settings_test::SettingsTest_canLoadString` | clean | clean | - |
| `settings_test::SettingsTest_canLoadVerify` | clean | clean | - |
| `settings_test::SettingsTest_canSaveBools` | clean | clean | - |
| `settings_test::SettingsTest_canSaveDoubles` | clean | clean | - |
| `settings_test::SettingsTest_canSaveDiffServ` | clean | clean | - |
| `settings_test::SettingsTest_canSaveEncryptionMode` | clean | clean | - |
| `settings_test::SettingsTest_canSaveLogLevel` | clean | clean | - |
| `settings_test::SettingsTest_canSaveMode` | clean | clean | - |
| `settings_test::SettingsTest_canSaveNullableString` | clean | clean | - |
| `settings_test::SettingsTest_canSavePort` | clean | clean | - |
| `settings_test::SettingsTest_canSavePreallocation` | clean | clean | - |
| `settings_test::SettingsTest_canSavePreferredTransport` | clean | clean | - |
| `settings_test::SettingsTest_canSaveSizeT` | clean | clean | - |
| `settings_test::SettingsTest_canSaveSleepPerSecondsDuringVerify` | clean | clean | - |
| `settings_test::SettingsTest_fixupFromPreferredTransports` | clean | clean | - |
| `settings_test::SettingsTest_canSaveString` | clean | clean | - |
| `settings_test::SettingsTest_canSaveVerify` | clean | clean | - |
| `settings_test::SettingsTest_fixupToPreferredTransports` | clean | clean | - |
| `rename_test::RenameTest_multifileTorrent` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `rename_test::RenameTest_partialFile` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedDndAndPrioritiesListsWrittenWithoutZeroLengthFiles` | unsupported: fcntl: unsupported command 0x25 | other (rc=1) | - |
| `rename_test::RenameTest_singleFilenameTorrent` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_p6TimeCheckedEmptyListLoads` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedDndAndPrioritiesFullLengthLists` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedDndAndPrioritiesListsOfUnusableLength` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedDndAndPrioritiesShortListsWithoutZeroLengthFiles` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedFilenamesEntryCollidingWithUnlistedFile` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedFilenamesFullLengthList` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedFilenamesFullLengthListWithDuplicate` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedFilenamesListLongerThanFileCount` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedFilenamesListOfUnusableLength` | other (rc=1) | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedFilenamesListWrittenWithoutZeroLengthFiles` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedFilenamesShortListWithoutZeroLengthFiles` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedFilenamesUnusableEntry` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `resume_test::ResumeTest_savedMtimesListWrittenWithoutZeroLengthFiles` | unsupported: fcntl: unsupported command 0x25 | unsupported: fcntl: unsupported command 0x25 | - |
| `remove_test::RemoveTest_RemovesSingleFile` | clean | clean | - |
| `remove_test::RemoveTest_RemovesSubtree` | clean | clean | - |
| `remove_test::RemoveTest_LeavesNonJunkAlone` | clean | clean | - |
| `remove_test::RemoveTest_RemovesLeftoverJunk` | clean | clean | - |
| `remove_test::RemoveTest_LeavesSiblingsAlone` | clean | clean | - |
| `remove_test::RemoveTest_PreservesDirectoryHierarchyIfPossible` | clean | clean | - |

## Re-run on port 5f2a1f78 (A29, 2026-11-18)

Commit under test: port 5f2a1f78 (code identical to 973e1132). Only the 28 TB-only UB rows above plus `BufferTest_Numbers` were re-run. Old TB column = the table above; new TB/SB from the re-run. Frame = first `crates/libtransmission/src` frame in Miri's trace (file:line:col). Verdicts: TB-UB-PROJECT = UB under TB with the project frame; OTHER = timeout (600 s) or a non-UB exit; FIXED = clean under TB.

Commands:

```
# gate root: target/wt/A29-miri (detached 5f2a1f78; upstream/third-party and upstream/web/public_html cloned; stale tr-*-sys build dirs removed in the gate copy)
MIRI_TREE=1 MIRI_ONLY='<anchored regex of the 28 names + buffer_test::BufferTest_Numbers>' MIRI_TIMEOUT=600 MIRI_JOBS=4 scripts/miri.sh peer_mgr_wishlist_test buffer_test   # TB
MIRI_ONLY='<same regex>' MIRI_TIMEOUT=600 MIRI_JOBS=4 scripts/miri.sh peer_mgr_wishlist_test buffer_test                             # SB
```

Logs: `ci-logs/miri-A29-tb28.log` (rc 1), `ci-logs/miri-A29-tb28.tsv`, `ci-logs/miri-A29-sb28.log` (rc 1), `ci-logs/miri-A29-sb28.tsv`. Per-test Miri output in the gate copy (`target/linux-nightly/miri-out/`, not committed).

| Test | Old TB (doc) | New TB | New SB | First project frame | Miri error kind | Verdict |
|---|---|---|---|---|---|---|
| `buffer_test::BufferTest_Numbers` | clean | clean | clean | - | - | clean under TB and SB (no change) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_doesNotRequestBlockAfterBlockCompleted` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_doesNotRequestPieceAfterPieceCompleted` | UB | clean | clean | - | - | FIXED |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_doesNotRequestSameBlockTwice` | UB | clean | clean | - | - | FIXED |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotBadPieceResetsPiece` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotBitfieldIncrementsReplication` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotBlockResortsPiece` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotChokeResetsRequestedBlocks` | UB | other (rc=1) | timeout | - | - | OTHER: other (rc=1) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotHaveAllDoesNotAffectOrder` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotHaveIncrementsReplication` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotRejectResetsBlock` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_gotRejectResortsPiece` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_peerDisconnectDecrementsReplication` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_sentCancelResetsBlocks` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_sentRequestsResortsPiece` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_sequentialDownloadFromPieceResortsCandidates` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_setFileWantedUpdatesCandidateListAdd` | UB | UB: read access through <wildcard> at alloc65602[0xc0] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_setFileWantedUpdatesCandidateListAddHad` | UB | UB: read access through <wildcard> at alloc65420[0xc0] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_setFileWantedUpdatesCandidateListRemove` | UB | UB: read access through <wildcard> at alloc65443[0xc0] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_settingPriorityResortsCandidates` | UB | UB: read access through <wildcard> at alloc65604[0x40] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_settingSequentialDownloadResortsCandidates` | UB | timeout | timeout | - | - | OTHER: timeout (600 s) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentDeselected2ConsecutivePieces` | UB | UB: read access through <wildcard> at alloc65525[0xc0] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentDeselectedPiece` | UB | UB: read access through <wildcard> at alloc65575[0xc0] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentGot2ConsectutiveBadPieces` | UB | UB: read access through <wildcard> at alloc65501[0x20] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentGotBadPiece` | UB | UB: read access through <wildcard> at alloc65603[0x20] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentGotBadPieceSurroundingCompleted` | UB | UB: read access through <wildcard> at alloc65728[0x20] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentPreviouslyCompletedPieceCorrupted` | UB | UB: read access through <wildcard> at alloc65507[0x20] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentSelected2ConsecutivePieces` | UB | UB: read access through <wildcard> at alloc65472[0xc0] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |
| `peer_mgr_wishlist_test::PeerMgrWishlistTest_unalignedTorrentSelectedPiece` | UB | UB: read access through <wildcard> at alloc65645[0xc0] is forbidden @ /usr/local/rustup/toolchains/nightly-2026-11-10-aarch64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/cell.rs:560:18 | timeout | crates/libtransmission/src/crypto_utils_openssl.rs:381:29 | read access through \<wildcard\> forbidden (in openssl rand_bytes, via tr_rand_buffer_crypto) | TB-UB-PROJECT (crypto_utils_openssl.rs) |

Old TB frames in the table above (observable.rs:197:32, peer_mgr_wishlist.rs:1274:8, or none) are replaced by the new frame: all 12 new UB rows point at `crypto_utils_openssl.rs:381:29` (`openssl::rand::rand_bytes` in vendor/openssl is frame 0; the project frame is the first in-crate frame).

Counts (29 tests): TB-UB-PROJECT 12, FIXED 2 (doesNotRequestPieceAfterPieceCompleted, doesNotRequestSameBlockTwice), OTHER 14 (13 timeout, 1 rc=1 gotChokeResetsRequestedBlocks), BufferTest_Numbers clean under TB and SB (row unchanged, the same as the doc). SB: 3 clean, 26 timeout, 0 UB.
