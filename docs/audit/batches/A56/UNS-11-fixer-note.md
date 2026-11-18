# A56 UNS-11 fixer note

Unsafe per module (grep -c unsafe), before -> after: resume.rs 7->2, torrent_files.rs 2->0, magnet_metainfo.rs 7->4, torrent_magnet.rs 5->5, tests/resume_test 25->1, tests/torrent_magnet_test 9->6, tests/torrent_metainfo_test 5->0, tests/torrent_files_test 1->0, tests/magnet_metainfo_test 1->0. Total 60 -> 18 in these files (count-unsafe.sh TOTAL 3281 baseline -> 3237 on this tree).

## Converted
- resume.rs: `subpaths`/`sorted` are `Vec<Vec<u8>>` (owned; sort/adjacent compare/index safe); `err` is `Option<&'static [u8]>` (no `cstr_to_sv`). The statements track C changes (`set_raw_slice`) untouched.
- torrent_files.rs: `toupper` = `u8::to_ascii_uppercase`; `remove_bytes(.., &mut dyn FnMut(&[u8]), ..)` is the real impl, `remove(.., FnMut(*const c_char), ..)` stays as a thin safe wrapper (torrent.rs and tests call it); `move`'s callback uses the slice form.
- magnet_metainfo.rs: `bitzi::base32_to_sha1(out: &mut [u8; 20], in: &[u8], inlen)` safe (indexing, `fill`, `in[i] as c_char` keeps the x86_64 signed / aarch64 unsigned char behaviour).
- tests: `ctor.metainfo()`/`ctor.save` instead of raw derefs; `session()` instead of `*session_`; `torrentInit` returns `&tr_torrent` (one unsafe in the fixture, `torrentInitPtr` kept for the `ResumeHelper` test which needs `&mut`); `torr(tor)` in torrent_magnet_test; `tr_logGetQueue_vec()` in torrent_files_test; slice `&buf[..len]` in magnet_metainfo_test.

## Deferred (reason)
- resume.rs:296 `tr_peerMgrAddPex` (unsafe fn in peer_mgr.rs, held); resume.rs `(*t.session).resumeDir()` (no safe session accessor; torrent.rs held by RW-27).
- magnet_metainfo.rs: 3x `tr_urlPercentEncode` (unsafe fn in web_utils.rs, UNS-14) and `&*scheme` (`tr_url_parsed_t.scheme` is `*const [u8]`, web_utils.rs).
- torrent_magnet.rs: `tr_variantDictAddDict` raw return (variant.rs, UNS-12), `tr_session::queue_session_thread` and `torrents().get` raw pointer (session.rs/torrents.rs held), the ptr+len `set_metadata_piece` wrapper (peer_msgs.rs caller held).
- torrent_magnet_test: `AssertSend::new`, `run_in_session_thread` (session.rs unsafe fn), `(*tor).maybe_start_metadata_transfer`/`set_metadata_piece_slice` need `&mut` on the session thread; need a held-file session API.
- resume_test: 1 unsafe in the `torrentInit` fixture (owned by session; cannot be borrow-checked).

## Golden tests (pass on base 20aef877 and after)
- magnet_metainfo_test `uns11_base32_btih_matches_hex_and_magnet_round_trips`; torrent_files_test `uns11_move_carries_data_over`; torrent_files.rs `uns11_toupper_tests`. Before log: ci-logs/gr-A56-UNS11-before.log (3 passed); after: ci-logs/gr-A56-UNS11-after.log.

## Gates run
build --workspace --all-targets, clippy -D warnings, fmt --check clean; line-check OK on all 9 touched files; lib tests filters resume 19, torrent_magnet 5, torrent_metainfo 22, torrent_files 13, magnet_metainfo 7, move 31, rename 3, remove 11, uns11 3: all pass.
- UNS11b: restored 5 dropped EXPECT_NE!(null, tor) assertions in resume_test.rs (adapted to reference cast), removed tor_ref alias, fixed indentation.
