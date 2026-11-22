# RS-01 lint hit summary (scan at e6f81dcc)

Totals per lint:

- unsafe_op_in_unsafe_fn: 333
- clippy::needless_return: 59
- clippy::deprecated_cfg_attr: 6
- clippy::needless_lifetimes: 3
- clippy::needless_borrow: 2
- clippy::reserve_after_initialization: 2
- clippy::unused_unit: 2
- clippy::manual_range_contains: 2
- clippy::derivable_impls: 1
- clippy::too_many_arguments: 1
- clippy::unnecessary_map_or: 1
- clippy::needless_range_loop: 1
- clippy::explicit_auto_deref: 1
- clippy::needless_option_as_deref: 1
- ALL: 415

Flipped (scan worktree only, uncommitted): crates/libtransmission/src/lib.rs and tools/gen-mods/gen_mods.py: removed allow(unused_must_use), removed static_mut_refs from allow list, allow(unsafe_op_in_unsafe_fn) -> warn. crates/utils/src/lib.rs and crates/daemon/src/lib.rs: same three, plus removed unused_unsafe and clippy::all from allows (pedantic, nursery still allowed). No test crate roots carried these allows. Clippy run covered packages utils and daemon only; rustc lints from cargo check cover the whole workspace.

## Per file

| file | total | unsafe_op_in_unsafe_fn | clippy::needless_return | clippy::deprecated_cfg_attr | clippy::needless_lifetimes | clippy::needless_borrow | clippy::reserve_after_initialization | clippy::unused_unit | clippy::manual_range_contains | clippy::derivable_impls | clippy::too_many_arguments | clippy::unnecessary_map_or | clippy::needless_range_loop | clippy::explicit_auto_deref | clippy::needless_option_as_deref |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| crates/libtransmission/src/peer_io.rs | 112 | 112 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/peer_msgs.rs | 55 | 55 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/utils/src/remote.rs | 49 |  | 41 |  | 1 |  | 1 |  | 2 |  | 1 | 1 | 1 | 1 |  |
| crates/libtransmission/src/session.rs | 45 | 45 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/tr_utp.rs | 43 | 43 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/port_forwarding.rs | 22 | 22 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/peer_mgr.rs | 15 | 15 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/session_thread.rs | 15 | 15 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/daemon/src/daemon.rs | 13 | 1 | 9 |  |  | 2 | 1 |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/timer_ev.rs | 9 | 9 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/utils/src/show.rs | 6 |  | 5 |  |  |  |  |  |  |  |  |  |  |  | 1 |
| crates/libtransmission/src/tests/rw18_regress.rs | 5 | 5 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/utils/src/edit.rs | 5 |  | 2 |  | 2 |  |  |  |  | 1 |  |  |  |  |  |
| crates/libtransmission/src/tests/dht_test.rs | 4 | 4 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/tr_dht.rs | 4 | 4 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/utils/src/lib.rs | 4 |  |  | 4 |  |  |  |  |  |  |  |  |  |  |  |
| crates/daemon/src/lib.rs | 2 |  |  | 2 |  |  |  |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/shim/slice.rs | 2 | 2 |  |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/tr_assert.rs | 2 |  |  |  |  |  |  | 2 |  |  |  |  |  |  |  |
| crates/utils/src/create.rs | 2 |  | 2 |  |  |  |  |  |  |  |  |  |  |  |  |
| crates/libtransmission/src/shim/strings.rs | 1 | 1 |  |  |  |  |  |  |  |  |  |  |  |  |  |
