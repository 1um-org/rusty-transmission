# RS-01 pass 2 lint hit summary (scan at 15212a09, C100-R)

Totals per lint:

- unsafe_op_in_unsafe_fn: 209
- clippy::deprecated_cfg_attr: 6
- clippy::needless_borrow: 2
- clippy::reserve_after_initialization: 1
- ALL: 218

unused_must_use: 0 (no site)
static_mut_refs: 0
unused_unsafe: 0

Flipped (scratch, patch RS-01-lintflip-pass2.patch): as A105 patch; utils and daemon allow(clippy::needless_return, pedantic, nursery). Scan: cargo check --workspace --all-targets; cargo clippy -p utils -p daemon --all-targets (dev.sh, message-format short).

## Production files

| file | total | unsafe_op_in_unsafe_fn | clippy::deprecated_cfg_attr | clippy::needless_borrow | clippy::reserve_after_initialization |
|---|---|---|---|---|---|
| crates/libtransmission/src/peer_io.rs | 112 | 112 |  |  |  |
| crates/libtransmission/src/session.rs | 45 | 45 |  |  |  |
| crates/libtransmission/src/timer_ev.rs | 9 | 9 |  |  |  |
| crates/libtransmission/src/ev_loop.rs | 6 | 6 |  |  |  |
| crates/daemon/src/daemon.rs | 4 | 1 |  | 2 | 1 |
| crates/libtransmission/src/tr_dht.rs | 4 | 4 |  |  |  |
| crates/utils/src/lib.rs | 4 |  | 4 |  |  |
| crates/daemon/src/lib.rs | 2 |  | 2 |  |  |
| subtotal | 186 | | | | |

## Test files

| file | total | unsafe_op_in_unsafe_fn | clippy::deprecated_cfg_attr | clippy::needless_borrow | clippy::reserve_after_initialization |
|---|---|---|---|---|---|
| crates/libtransmission/src/tests/rw31f_migrated.rs | 23 | 23 |  |  |  |
| crates/libtransmission/src/tests/dht_test.rs | 4 | 4 |  |  |  |
| crates/libtransmission/src/tests/rw31f_ev_loop_unit.rs | 3 | 3 |  |  |  |
| crates/libtransmission/src/tests/rw31f_loop_cases.rs | 2 | 2 |  |  |  |
| subtotal | 32 | | | | |

## Other crate roots carrying the allows (not flipped, reported)

- crates/tr-{crcany,dht,libb64,libdeflate,libevent,libnatpmp,libpsl,libutp,miniupnpc,openssl,wildmat}-sys/src/lib.rs line 3: `#![allow(clippy::all, dead_code, unsafe_op_in_unsafe_fn)]`. No unused_must_use, static_mut_refs or unused_unsafe allow there.
- crates/libtransmission/src/lib.rs and tools/gen-mods/gen_mods.py still list `unused_unsafe` (not part of the flip task); `clippy::all` stays allowed there (clippy not run on libtransmission).
- crates/libtransmission/src/tests/cache_test.rs:148 has a local `#[allow(..., clippy::all)]`.
- No tests/*.rs harness root and no other tools crate carries unused_must_use, static_mut_refs or unsafe_op_in_unsafe_fn allows.
- session_thread.rs: 0 hits at this base (A105 expected ~15).
