# BF5f: build-fix, sub-wave 5f (rpcimpl + api-compat-test)

Method: followed BF5f-brief.md. `rpcimpl` and `api_compat_test` registered with tools/gen-mods (torrents_test `#[path]` line restored by hand, D-111(j)); stubs/rpcimpl.rs deleted (it carried no DEV rows); `cargo check -p libtransmission --tests` under the D-104 lock until clean (one syntax error, then 233 resolve/type errors); then CI. Fixes below are translation errors (D-093(a)) unless a DEV id is given.

## Changes per file (classification)

- `src/lib.rs`, `src/tests/mod.rs`: registration.
- `src/stubs/rpcimpl.rs`: deleted.
- `src/rpcimpl.rs` (translation errors): unclosed loop block in `make_tracker_stats_vec` (missing `idx += 1; } }`); import block for the cc part (std::ffi, BTreeMap/BTreeSet, shim, values, announcer, crypto_utils, error, file*, interned_string, net, peer_mgr, bandwidth, torrent_ctor, tr_strbuf, version, web, web_utils); `Error` module re-exports `Error__2::*` (so `Error::to_string` from api_compat.rs resolves); duplicate `tr_variant__Val for Error::Code` removed (api_compat.rs owns it); `rpcNotify` calls are `tr_session::rpcNotify(session, ..)` (session.rs raw receiver, D-115 a1); `Map::value_if` instead of `value_if__2` (15 sites); `shim::B`; `is_valid__2`; `make_torrent_info(.., &Fields)`; `Values__UnitsEnum` bound; `let mut torrents`; static `map` renamed `MAP_STORAGE`; 8 `&mut *tor` call-scoped reborrows for set_labels/set_file_dls/set_file_priorities/add_tracker_urls/replace_trackers; handler tables built through `sync_handler_some`/`async_handler_some` (fn item to fn pointer); `tr_logAddDebug!` takes bytes; autoref lint in batch response closure; 38 SAFETY notes.
- DEV rpcimpl.450: `SessionSetter` is `Option<Box<dyn FnMut>>` (nullable); setter call tests it. DEV rpcimpl.451: `SessionGetter` stays non-nullable (all 58 entries have one); gap tags of cc.07 resolved.
- `src/tests/api_compat_test.rs` (test translation error): `B(name)` is `shim::B(name)` (4 sites); no assertion changed.
- `DEVIATIONS.md`: locators of 21 active rpcimpl rows re-derived (part-file paths to src lines); 2 new rows; nothing deleted.

## Failures and fixes

No test failed: 569 passed / 0 failed / 9 ignored in libtransmission (566 + ApiCompatTest 3). No scheduled test reaches the rpc_server stub.

## Evidence

- ci-logs/ci-run-p2w5-BF5f.log: CI PASSED. ci-logs/cargo-test-p2w5-BF5f.log (test-threads=1). ci-logs/pass-compare-p2w5-BF5f.log: 442 expected, 441 passed, 0 failed, 1 missing (TorrentsPieceSpanTest.exposesFilePieceSpan, D-110), 7 extra.
- count-unsafe: MISSING 0. count-stubs: 1 file (rpc_server, 24 items).
- devcheck (rpcimpl api_compat session torrent): checked 173, bad 2 (torrents.001 NOFILE and session_id.005, both withdrawn rows, expected).

## D-112 C2 list

- rpcimpl.rs torrentVerify (~868): `tr_torrentVerify(tor)` takes no callback; rpcNotify follows, no free.
- torrentSetLocation (~2553): `set_location(.., null callback)`; tor used afterwards only as the rpcNotify argument; no completion callback.
- torrentRenamePath (~2645): callback `torrentRenamePathDone` (2605) uses `tor` and the idle record inside the callback; nothing touches torrents[0] after `rename_path`.
- torrentRemove (~818): `tr_torrentRemove(tor, .., None)`; no access to tor after it in the loop.
- Idle/done: `tr_rpc_idle_done` frees the idle record (Box::from_raw); every call site returns right after it.

## Notes for review

1. 8 `&mut *tor` reborrows from `*mut tr_torrent` (torrentSet) and `(*session)` borrows of returned collections (bandwidthGroups, torrents) are aliasing questions for the RF.
2. `session_accessors` uses a `shim::Global` BTreeMap with a `&'static mut`; handler tables likewise.
3. The 38 added SAFETY notes are generic by pattern.
4. gen-mods drops the torrents_test `#[path]` line (restored by hand).
