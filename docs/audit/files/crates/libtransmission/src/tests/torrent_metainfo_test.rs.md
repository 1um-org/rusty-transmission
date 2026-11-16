# crates/libtransmission/src/tests/torrent_metainfo_test.rs
lines: 508 | unsafe: 7

## BUG?
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:452 — utf8Test drops the upstream macOS-clang `GTEST_SKIP()` (C++ lines 455-458), so it runs on darwin where upstream skips it for non-deterministic invalid-UTF-8 conversion.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:180 — parseBencFuzzRegressions ignores the `parse_benc` result and asserts nothing, so it only checks for absence of a crash (same as upstream).
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:302 — `tr_ctorFree(ctor)` (also :240) is skipped if an earlier assertion aborts the test body, leaking the ctor in failing runs only.

## UNSAFE
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:222,273 — removable-with-refactor (RAII wrapper over `tr_ctor` with a safe `set_metainfo_from_file`) — `&mut *ctor` exists only because `tr_ctorNew` returns a raw `*mut tr_ctor`.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:228 — removable-with-refactor (same wrapper with a safe `metainfo()` getter) — raw `*const` from `tr_ctorGetMetainfo` is dereferenced inline.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:233,237 — removable-with-refactor (wrapper returns `&tr_torrent_metainfo` tied to the ctor lifetime) — `info_dict_offset()` and `info_dict_size()` read through a raw pointer.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:261,279 — removable-with-refactor (same wrapper with a safe `save(path)`) — `(*ctor).save` goes through the raw pointer.

## RUSTIFY
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:217,256 — raw `*mut tr_ctor` from `tr_ctorNew` with manual `tr_ctorFree` at :240 and :302; an owned RAII handle removes both the raw pointer and the manual free.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:219,258,268 — errors come back through an `Option<&mut tr_error>` out-param and are reset by reassignment at :268; a `Result` return removes the out-param.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:225,276 — `EXPECT_FALSE!(error.operator_bool(); error)` mirrors a C++ bool conversion on an out-param; `Result::is_err()` would replace it.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:404,461 — asset paths are built with `format!(...).into_bytes()`; a `Path::join` on the asset dir avoids the ad-hoc String round trip.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:214,250,311,323,345,363 — the same `tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/...")))` asset-path construction is repeated six times; an `asset(name)` helper removes it.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:315,327,349,367,444 — the `parse_torrent_file(path, None, None)` assertion is repeated across five tests; a shared loader helper would cover them.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:225,276,282,300 — the same `EXPECT_FALSE!(error.operator_bool(); error)` check appears four times.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:137-144 — `concat!(BEFORE_PATH!(), ..., AFTER_PATH!())` is repeated eight times in the table; a shared prefix/suffix helper would shorten it.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:76,78 — `metainfo.base.parseMagnet` and `metainfo.base.announce_list` are mixed with direct `metainfo.file_count()` (:78) and `metainfo.parse_benc` (:160), a sign of a hand-written forwarding layer.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:58 — TEST-ONLY: `pub type TorrentMetainfoTest = SessionTest;` has no production caller.
- crates/libtransmission/src/tests/torrent_metainfo_test.rs:88,95 — TEST-ONLY: `BEFORE_PATH` and `AFTER_PATH` macros have no production caller.

## COMPLEXITY
- none

## REWRITE?
no — the bodies are linear test code; the non-idiomatic parts are the C-API ctor and error out-param shims, which can be fixed locally.
