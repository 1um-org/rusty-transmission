# B03 BUG-04: peer_msgs remote-input bounds (PW-B1 high, PW-B2, PW-B5, PW-B6, PW-B7, PW-B8)

Branch B03-BUG-04 (from B03 at 83cbb57). Decision D-1211. DEV peer_msgs.463-474, UPSTREAM_BUGS "Fixed in audit" entries UB-peer_msgs-bounds-001/002 and UB-peer_msgs-ltep-001.

## Changes (crates/libtransmission/src/peer_msgs.rs)
- Helpers and caps, before `is_message_length_correct` (~1937): `MAX_PIECES_WITHOUT_METAINFO` (2^20), `MAX_LTEP_MESSAGE_LEN` (1 MiB), `max_message_len`, `have_index_accepted`, `piece_index_in_range`, `request_fits_in_piece`, `metadata_piece_fits`, `ltep_port`, `ltep_ext_id` (DEV .463).
- Have handler (~3432): without metainfo, index >= 2^20 is ignored (DEV .464, PW-B1).
- can_read (~4089): after id and length are known, length above `max_message_len` publishes GotError(EMSGSIZE) and returns Err before buffering (DEV .465, PW-B2).
- ut_metadata Data bounds (~3233): checked arithmetic, piece >= 0 (DEV .466, PW-B5).
- is_valid_request (~4545): u64 end check (DEV .467, PW-B6).
- LTEP ut_pex / ut_metadata ids (~2963, ~2979): 0..=255 or absent (DEV .468, .469, PW-B7).
- LTEP port (~3112): 1..=65535 or ignored (DEV .470, PW-B7).
- FextReject (~3725): index past last piece, or offset/offset+length outside that piece, ignored before piece_loc (DEV .471, .473, PW-B8). New helper `block_range_in_piece`.
- read_piece_data / Piece (~3788): index past last piece, or offset/offset+len outside that piece, refused, ERANGE + Err (DEV .472, .474, PW-B8).

block_info.rs:195-197 is unchanged. piece_loc is piece*piece_size+offset and unclamped, so the handlers now bound both the index and the offset (.471-.474). byte_loc's u32 block truncation then needs a byte offset above about 64 TiB (2^32 blocks of 16 KiB); it is not claimed unreachable in general, only out of reach for any in-piece offset of a real torrent. Lines ~354/~370 (other B03 units) are not touched.

## Tests (crates/libtransmission/src/tests/peer_msgs_test.rs, Rust-only section)
Entry-point tests: wire bytes written to a socket pair reach the real dispatcher (can_read -> process_peer_message), as in tools/difftest's peer driver (helper `bug04_feed`; the io is non-blocking, else it blocks the session thread). Each fails on the parent code:
- SessionTest.bug04_entry_have_huge_without_metainfo (PW-B1, magnet torrent, Have 0x0FFFFFF0, has().count() must stay 0)
- SessionTest.bug04_entry_message_length_cap (PW-B2, 0x7FFFFFFF prefix with id 20, EMSGSIZE event)
- SessionTest.bug04_entry_fext_reject_offset_outside_piece (PW-B8, index 0 offset 81920 must not unset block 5; in-piece spelling still does)
- SessionTest.bug04_entry_piece_index_and_offset_outside_piece (PW-B8, Piece (0,81920), (33,0), (0x80000000,0) give ERANGE)
Helper tests, kept as extra coverage: PeerMsgs.boundsMessageLenCapped, boundsHaveIndexCapWithoutMetainfo, boundsPieceIndexInRange, boundsRequestEndNoWrap, boundsMetadataPieceNoOverflow, boundsLtepPortAndExtId, boundsBlockRangeInPiece.
- SessionTest.bug04_entry_ut_metadata_piece_overflow (PW-B5, ext id 3 Data with piece 2^62-1: debug overflow panic at peer_msgs.rs:3175 on the parent, no panic after)
- SessionTest.bug04_entry_ltep_port_and_ids_out_of_range (PW-B7, LTEP handshake p=70000 gives no ClientGotPort event, ut_pex=300 leaves can_send_ut_pex false; parent publishes GotPort(4464) and ut_pex_id_=44)
PW-B6 has no entry-point test: piece_loc adds offset and length in u64, so on any torrent under 4 GiB the err-5 check (piece_loc().byte > total_size) already refuses the wrapped request on the parent; the wrap only matters on a torrent over 4 GiB, which the fixture cannot build. It stays on the helper test boundsRequestEndNoWrap. The swarm differential tests were not run (no G0, D-626).

## Evidence
- Before (parent peer_msgs.rs from 83cbb57, helper tests removed since they do not compile there): ci-logs/gr-B03-BUG-04-before.log. All 6 entry-point tests FAILED/panicked (B5 panics with overflow), e.g. message_length_cap at peer_msgs_test.rs:252 (`out.events.iter().any(EMSGSIZE)` Actual false), piece_index_and_offset_outside_piece at :277 (3 failures, no ERANGE); have_huge and fext_reject also failed.
- After: ci-logs/gr-B03-BUG-04-after.log. `test result: ok. 15 passed; 0 failed` (whole peer_msgs_test module, 6 entry-point + 7 helper tests ok). fmt --check rc 0, clippy -D warnings rc 0 (ci-logs/fmt-B03-BUG-04.log, clippy-B03-BUG-04.log).
- Devcheck: findings 0 (1508 DEV rows).
- Unsafe counts (grep -c unsafe) vs 83cbb57: peer_msgs.rs 99 / 99; block_info.rs 0 / 0; tests/peer_msgs_test.rs 7 / 10. The 3 added blocks in the test fixture are unavoidable (tr_session::run_in_session_thread is an unsafe fn, as is raw peer io/msgs construction, same as the existing phase4 test); the socket pair, writes and callback data use safe std APIs (UnixStream, static map keyed by id); each has a `// SAFETY:` comment.
