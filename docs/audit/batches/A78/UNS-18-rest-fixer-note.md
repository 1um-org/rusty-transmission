# A78 UNS-18 rest fixer note (rpcimpl)

Worker 78-4, branch A78-RW22 (after RW-22), base 3e8b12ed. Files touched: `rpcimpl.rs`, `tests/uns18_regress.rs` (new), `tests/mod.rs` (one line), ci-logs, records. Not touched: session.rs (no forced line), rpc_server.rs, api_compat.rs, rpc_test.rs, api_compat_test.rs, rw22_regress.rs.
Commits: 45dc3a03 golden tests (pass on base), d1f529eb code change, then the records commit.

## Done
- torrent-get: `make_torrent_info_map`/`make_torrent_info_vec` build the stat record by value (`torrent_ref(tor).stats()`); the two `unsafe { &*tr_torrentStat(..) }` derefs are gone (rpcimpl.rs 833, 844). `tr_torrentStat` only copied `stats()` into `tor.stats_` and returned a pointer to it; nothing else reads `stats_` (grep: torrent.rs only), so the response is unchanged. 2 removed (a plain safe call, no bridge), plus one `torrent_mut` less.
- torrent-add: `torrent_add_check_args` + `file_list_from_list` + the `try_from(..).unwrap_or_default()` re-parses became `TorrentAddArgs::parse` (peer_limit, bandwidth_priority, sequential_download_from_piece, five file-index lists). Same check order, same error strings, same skip of non-integer list items; the handler uses the parsed values. Not an unsafe change (it had none); done because the plan asks for it and it was byte-safe (pinned by Uns18GoldenTorrentAdd, 21 cases incl. order of the first bad key, Tr4 form, check-before-download-dir).

## Re-entrancy table (new borrows)
| borrow | callees | can they re-enter rpcimpl or the session? | why not aliased |
|---|---|---|---|
| `torrent_ref(tor).stats()` (shared, one expression, twice) | `tr_torrent::stats()` (reads torrent fields, session through `tor.session` read only) | no: no callback, no notify | the reference ends with the expression; the `tr_stat` is an owned copy used afterwards |
No `&mut tr_session` or `&mut tr_torrent` was added; `torrent_mut` was dropped from these two sites.

## Not done (file:line in rpcimpl.rs after this change, home)
- `sess_set!`/`sess_get!` (306, 328) and `session_ref`/`session_mut` (345, 351): the callees (`tr_sessionSetX` etc., `setDefaultTrackers__raw` 1816) take a raw `*mut/*const tr_session` in session.rs; a safe call needs those signatures changed to references (many lines in session.rs, track C is landing there). Home: RW-17 (session setters taking references). The session pointer of the handlers stays raw because of rpcNotify (RW-19).
- getTorrents (355) still returns raw `*mut tr_torrent`: ids would need `session.torrents().get(id)` (raw pointer again) and the torrent C-API in torrent.rs plus `tr_torrentsQueueMove*` take that pointer form; the handlers need the raw pointer for `rpcNotify` (397-494, 1188, 1205). No unsafe is in getTorrents itself (it uses `session_mut`/`torrent_ref`). Home: RW-19 (rpcNotify queueing) then ids.
- rpcNotify sites 397-494, 1188, 1205, 1385, 2108, 2146: RW-19.
- 591 `&*announce_parsed.sitename` and 1443 `&*p.scheme` (`*const [u8]` fields of `tr_url_parsed`): need a safe accessor in the url/announce_parsed types (A06/A10 files). Home: RW-21 / url owner.
- 1217 `Box::from_raw` (idle data), 1261/1314/1407 `tr_webGetResponseStr`, 1300/1361/1566 `tr_session::fetch`, 1348 `tr_blocklistSetContent`, 1421 block, 2198 `AssertSend`, 2318 `unique_lock`: unchanged, signatures in web.rs/session.rs/blocklist (RW-17, RW-19, web owner).

## Tests (before -> after)
- Group: `cargo test -p libtransmission --lib -- --test-threads=4 tests::rpc_test tests::api_compat_test tests::phase6_regress tests::rw22_regress tests::uns18_regress rpcimpl::`.
- Before: 50 passed, 0 failed, 2 ignored (ci-logs/A78-UNS18-before.log). After: 50 passed, 0 failed, 2 ignored (ci-logs/A78-UNS18-after.log).
- New test: tests::uns18_regress (1 test, 21 pinned torrent-add responses). Changed lines of existing tests: none.
- clippy -p libtransmission --all-targets -D warnings rc 0, `cargo fmt --all --check` rc 0 (ci-logs/A78-UNS18-clippy.log). devcheck: 0 findings.
- ASan (`scripts/asan.sh test` on the six groups): rc 0; rpcimpl clean, the five test groups LEAK(harness) only (accepted class): ci-logs/asan-A78-UNS18.log, .rc.

## Unsafe (scripts/count-unsafe.sh)
- Before: TOTAL 1861 (production 1358, test 503); rpcimpl.rs 33. After: TOTAL 1859 (production 1356, test 503); rpcimpl.rs 31.
- 2 removed, 0 concentrated (D-685). No unsafe added.
