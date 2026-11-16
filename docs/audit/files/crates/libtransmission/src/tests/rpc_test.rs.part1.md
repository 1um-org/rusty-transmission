# crates/libtransmission/src/tests/rpc_test.rs lines 1-885
lines: 885 | unsafe: 13

## BUG?
- crates/libtransmission/src/tests/rpc_test.rs:575,677,766 — `future.get()` blocks with no timeout, so if `tr_rpc_request_exec` never invokes the callback a regression hangs the suite instead of failing.
- crates/libtransmission/src/tests/rpc_test.rs:575-626 — `ASSERT_TRUE!` at 575 returns early from the test before the `tr_torrentRemove` cleanup at 626, leaking the torrent created at 532 on failure.
- crates/libtransmission/src/tests/rpc_test.rs:677-693 — `ASSERT_TRUE!` at 677/681/687 returns before the `tr_torrentRemove` cleanup at 693, leaking the torrent created at 636 on failure.
- crates/libtransmission/src/tests/rpc_test.rs:229 — `jsonrpc` is set via a raw `c"1.0".as_ptr()` while other tests use `Version` (311, 406, 539, 703, 737); the test-level value diverges in form, not in content, so the two paths are not exercised identically.

## UNSAFE
- crates/libtransmission/src/tests/rpc_test.rs:88,113,176,246,328,423,491,718,800,864 — removable-with-refactor (return the response from a helper, or capture into `Rc<RefCell<Option<tr_variant>>>` instead of a raw `*mut tr_variant`) — the raw pointer only ferries a value out of a Rust-side callback to a stack local; `tr_rpc_request_exec` is a crate function, not FFI.
- crates/libtransmission/src/tests/rpc_test.rs:567,669,763 — removable-with-refactor (move the `Promise` into the `FnOnce` callback, or use a channel such as `std::sync::mpsc`, instead of a raw `*mut shim::Promise`) — the raw pointer to a stack promise is only sound because `future.get()` blocks until `set_value` runs; not FFI.

## RUSTIFY
- crates/libtransmission/src/tests/rpc_test.rs:73-77,86 — `if request.is_none() { return ...; }` followed by `request.as_mut().unwrap()` should be a `let Some(mut request) = ... else { return Vec::new(); };`.
- crates/libtransmission/src/tests/rpc_test.rs:92 — explicit `return serde.to_string(&response);` as the function tail; a tail expression is idiomatic.
- crates/libtransmission/src/tests/rpc_test.rs:346,586 — `match tr_variant__Type(request_id.index() as u8)` is an integer-as-enum cast of the variant index; match on the typed index enum directly.
- crates/libtransmission/src/tests/rpc_test.rs:625,692,772 — manual `tr_torrentRemove(tor, false, None, std::ptr::null_mut())` with a raw torrent pointer; an RAII guard would run on early return and remove the manual cleanup.
- crates/libtransmission/src/tests/rpc_test.rs:827 — error code compared as `Error::METHOD_NOT_FOUND.0 as i64`; the enum-to-int cast is the C++ comparison carried over (already tagged deviation rpc_test.002).
- crates/libtransmission/src/tests/rpc_test.rs:315,410,543 — `request_map.operator_index(&TR_KEY_id).merge(request_id)` spells out C++ `operator[]().merge()` for a copy-insert.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/rpc_test.rs:85-89,110-114,173-177,243-247,325-329,420-424,488-492,715-719,797-801,861-865 — the same 5-line response-capture block (`let response__p ...; tr_rpc_request_exec(...Box::new(...))`) repeated 10 times, plus `makeRequest` at 61-94 repeats it a 11th time; one helper `exec_sync(session, req) -> tr_variant` removes all of them.
- crates/libtransmission/src/tests/rpc_test.rs:564-568,665-670,760-764 — the promise-capture block repeated 3 times; same helper idea as above (async variant).
- crates/libtransmission/src/tests/rpc_test.rs:119-140,182-203,226-283,320-350,390-460,811-837 — the ASSERT/EXPECT chain that extracts `error.code`, `error.message`, `error.data.error_string`, and `id` is repeated across roughly 8 tests; an `assert_error(response_map, code, message)` helper would cover them.
- crates/libtransmission/src/tests/rpc_test.rs:344-381,584-621 — the `switch (request_id.index())` over Int/Double/String/Null is duplicated between idSync and idAsync with identical arms.
- crates/libtransmission/src/tests/rpc_test.rs:547-549,649-651,743-745 — `"files-filled-with-zeroes/512"` and `"512_test"` params are duplicated in three tests.
- crates/libtransmission/src/tests/rpc_test.rs:531-533,635-637,729-731 — `zeroTorrentInit` plus `EXPECT_NE!(null, tor)` duplicated three times.
- crates/libtransmission/src/tests/rpc_test.rs:294-303,391-398,517-526 — the `ids` vector construction is duplicated in idSync, idWrongType, and idAsync.

## COMPLEXITY
- crates/libtransmission/src/tests/rpc_test.rs:293 idSync — ~6 branches (loop plus 5-arm match), 2-level nesting.
- crates/libtransmission/src/tests/rpc_test.rs:516 idAsync — ~7 branches (loop, match with 5 arms, plus cleanup), 2-level nesting.
- crates/libtransmission/src/tests/rpc_test.rs:63 makeRequest — 2 branches, 1 level; low.

## REWRITE?
no — a mechanical port of linear gtest bodies; the fixes are a shared capture helper, let-else, an RAII torrent guard, and typed-enum matching, not a restructure.
