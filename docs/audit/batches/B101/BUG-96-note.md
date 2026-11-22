# BUG-96: tr_dht_impl passed the Box root as libdht's closure while `&mut self` was protected

## Fix
`crates/libtransmission/src/tr_dht.rs` lines 892 (`announce_torrent`, `search`) and 996 (`periodic`): the closure argument changes from `self.self_ as *mut c_void` to `self as *mut Self as *mut c_void`, as upstream passes `this` (`upstream/libtransmission/tr-dht.cc:322`, `:376`). No other line of tr_dht.rs changed. Unsafe: 43 before, 43 after (`grep -c '\bunsafe\b'`).

## Paths
(a) `periodic(&mut self)` (tr_dht.rs:986-996), from `on_periodic_timer`, `handle_message`, and the constructor. (b) `announce_torrent(&mut self)` (887-892) from `on_announce_timer`, via `dht_search`, which calls the callback synchronously for locally stored peers. The callback reads `(*self__).mediator_` (1050, 1060); with the root pointer that read is a use of the parent tag while `&mut self` (a child) is strongly protected: Stacked Borrows UB. With `self` as the closure the callback's access is through a pointer derived from the protected reference: valid.

## Upstream and libdht check
libdht uses `closure` only during the call it was given in: `upstream/third-party/dht/dht.c` 1109/1123 (`expire_searches`), 1187/1261 (`search_step`), 1322/1351/1356 (`dht_search`), 2036/2165/2169/2292/2301 (`dht_periodic`). It never stores it (no assignment to a struct field; grep for `= closure`, `->closure` finds nothing). Upstream has no counterpart problem: it passes `this`, a plain pointer with no aliasing rules.

## Tests (crates/libtransmission/src/tests/dht_test.rs, appended, no existing line changed)
`DhtTest_BUG96_callbackInsidePeriodic`, `DhtTest_BUG96_callbackInsideSearch`. They use their own API (the existing mock never calls the callback, so it cannot reach either path) that calls libdht's callback synchronously with the closure it received, as dht.c does, plus fake timers. They are plain `#[test]`s, not `DhtTest` fixture tests: the fixture (libevent: `evthread_set_lock_callbacks`, session_thread.rs:374) is not runnable under Miri. Path (b) runs in `create()` (the constructor announces at once, tr_dht.rs:577); path (a) via `handle_message`, and in the constructor. The API object is boxed in the test mediator: inline in the mediator's bytes it would itself trip Stacked Borrows when the callback re-enters the mediator (a test artifact; production's API is a ZST in a Box and libdht is native code).

Miri cannot run `create()` as is: `get_nodes_from_name` calls `getaddrinfo` with `SOCK_DGRAM` (tr_dht.rs:1425), unsupported by Miri. For the evidence a one-line `if cfg!(miri) { return; }` at the top of that function was applied temporarily, in the worktree only, and removed before the commit. Proposal for track C (minimal permanent addition): that same line, so these tests run under `scripts/miri.sh dht_test` permanently; until then they are plain-cargo regression tests and Miri needs that line.

## Evidence (ci-logs/B101-bug96-*.log)
- `miri-before.log` (base tr_dht.rs, temp getaddrinfo line): both tests UB, `not granting access to tag ... strongly protected` at tr_dht.rs:1050:22.
- `miri-fix-b-only.log`: only line 892 fixed: both still UB at 1050 (path (a) remains), so each fix is needed.
- `miri-after.log`: both lines fixed: both tests pass under Miri.
- `cargo-before.log` (base code, new tests): 19 passed (17 existing + 2 new). `cargo-after.log`: 19 passed. Existing dht_test tests: 17 before, 17 after.
- `grep -c '\bunsafe\b'`: tr_dht.rs 43 -> 43; dht_test.rs 8 -> 13 (test API only: unsafe-contract trait methods, `call_back`, and their SAFETY lines).
- Changed existing test lines: none.
