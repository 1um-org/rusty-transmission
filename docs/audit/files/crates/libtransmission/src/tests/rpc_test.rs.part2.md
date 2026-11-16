# crates/libtransmission/src/tests/rpc_test.rs lines 886-1752
lines: 867 | unsafe: 4

## BUG?
- crates/libtransmission/src/tests/rpc_test.rs:1447,1450,1520,1523 — non-fatal `EXPECT_EQ!(1, torrents.len())` is followed by unchecked `torrents[0]` indexing, so a wrong length panics at the index instead of reporting cleanly; the C++ original dereferences `[0]` after `EXPECT_EQ` as well (UB there), so this is a test-diagnostic weakness, not a production bug.

## UNSAFE
- crates/libtransmission/src/tests/rpc_test.rs:976,1199,1428,1502 — removable-with-refactor (capture the response in a shared cell such as `Rc<RefCell<Option<tr_variant>>>`, or add a helper `exec_request(session, &mut req) -> tr_variant`) — the raw `*mut tr_variant` write exists only because the boxed callback cannot borrow the stack local; the SAFETY claim holds for these requests because `tr_rpc_request_exec` runs sync handlers here (checked in `crates/libtransmission/src/rpcimpl.rs:5038-5107`), but it would break if an async method (blocklist_update, port_test, torrent_add, torrent_rename_path; `rpcimpl.rs:5018-5022`) were sent in these tests.

## RUSTIFY
- crates/libtransmission/src/tests/rpc_test.rs:973,1196,1425,1499 — raw `response__p: *mut tr_variant` out-parameter smuggled into a boxed closure; replace with a shared cell or a return-value helper.
- crates/libtransmission/src/tests/rpc_test.rs:981-984,989-992,1202-1210,1431-1445,1507-1519 — manual `ASSERT_TRUE!(x.is_some()); let x = x.unwrap();` pairs; `let Some(x) = ... else { panic!(...) }` or `.expect(...)` collapses each pair to one step.
- crates/libtransmission/src/tests/rpc_test.rs:941,952 — `c"dnfsojnsdkjf".as_ptr()` passes a raw C-string pointer as a variant value; a plain `sv!(...)` value as used at 921 and 928 avoids the raw pointer.
- crates/libtransmission/src/tests/rpc_test.rs:1052,1054,1091,1161 — `shim::nullptr_t` used as a type tag to test for JSON null; an `is_null`-style accessor or `Option`-typed check is idiomatic.
- crates/libtransmission/src/tests/rpc_test.rs:1277 — `[tr_quark; 62]` relies on a hand-counted length; a slice `&[tr_quark]` removes the manual count (62 entries verified against upstream 1214-1275).
- crates/libtransmission/src/tests/rpc_test.rs:1367,1380 — `EXPECT_EQ!(Vec::<tr_quark>::new(), ...)` against an empty vec; `assert!(x.is_empty(), "{x:?}")` says the same thing.
- crates/libtransmission/src/tests/rpc_test.rs:1384,1462,1536 — manual `tr_torrentRemove(tor, false, None, null_mut())` on a raw pointer with no drop guard; a failing `ASSERT` earlier in the test (e.g. 1210 in sessionGet) skips cleanup and leaks the torrent into later tests.
- crates/libtransmission/src/tests/rpc_test.rs:891-963 — repeated `tr_variant__Map::new__2(N)` + `try_emplace` reassignment of one `request_map` in C++ style; building each request as a literal or `from([...])` is shorter and clearer.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/rpc_test.rs:969-977,1192-1200,1421-1429,1495-1503 — four identical copies of the `tr_rpc_request_exec` + response-capture block; one helper covers all four.
- crates/libtransmission/src/tests/rpc_test.rs:1035-1050,1064-1079,1103-1118,1134-1149 — the same JSON-RPC error `code`/`message` assertion block is repeated four times, with the id-null checks (1051-1054,1090-1093,1160-1163) and error_data checks (1080-1089,1150-1159) alongside; a single `assert_error(map, code, msg)` helper removes the duplication.
- crates/libtransmission/src/tests/rpc_test.rs:1174-1177,1391-1394,1469-1472 — identical `zeroTorrentInit(NoFiles)` + null-check prologue, and the cleanup at 1384,1462,1536 is identical too; one helper or guard covers both.
- crates/libtransmission/src/tests/rpc_test.rs:1644 — `RPC_NON_EXISTENT_PATH` is declared but never referenced in Rust, while the same path literal is hardcoded at 1661,1678,1707,1724; either use `concat!` with the const or drop it as unused.
- crates/libtransmission/src/tests/rpc_test.rs:1583-1595,1623-1635 and 1685-1696,1736-1747 — each pair of tests has an identical body differing only in request/response constants; a shared helper per pair removes the repetition.

## COMPLEXITY
- none

## REWRITE?
no — the remaining issues are local to the test file (raw out-param, repeated assertion blocks, manual cleanup) and are fixed by small helpers, not by restructuring the tests.
