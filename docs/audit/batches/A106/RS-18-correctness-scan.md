# RS-18 clippy::correctness / clippy::suspicious scan (worker 107-X104b, base 96419231)

Method: scratch only (never committed, reverted with git checkout; scratch .bak files removed).
`scripts/dev.sh cargo clippy -p libtransmission -p utils -p daemon --lib --bins --message-format short` (production targets, no tests). Heavy slot heavyA2, released.
- Run 1 (correctness): added `#![warn(clippy::correctness)]` after crates/libtransmission/src/lib.rs:20 (`#![allow(clippy::all, ...)]`); the 5 module-level `#![deny(clippy::not_unsafe_ptr_arg_deref)]` turned into warn and the 13 item-level `#[allow(clippy::not_unsafe_ptr_arg_deref)]` removed (as in BUG-104-class-scan.md). Log: ci-logs/A106-X104b-correctness.log.
- Run 2 (suspicious): same, with `#![warn(clippy::suspicious)]` instead. Log: ci-logs/A106-X104b-suspicious.log.
- Control: a planted `pub fn __plant(p: *mut u8){unsafe{*p=1}}` at the end of lib.rs was flagged in run 1 (lib.rs:548), so an item-level warn after allow(all) works. The plant is not counted below.
- utils and daemon: their crate roots allow only named lints (needless_return, pedantic, nursery), not clippy::all; 0 correctness and 0 suspicious hits there (both groups are on by default). libtransmission lib target compiles; no test code linted.
- Run 2 also printed 5 `not_unsafe_ptr_arg_deref` hits (torrent.rs:916, 3126, 3131, 3135, 7105). That lint belongs to correctness; they appear only because the module-level warn attributes (torrent.rs and others) stay on. They are not suspicious hits and are excluded.

## Correctness: 51 hits (all libtransmission)

| lint | hits |
|---|---|
| not_unsafe_ptr_arg_deref | 38 |
| absurd_extreme_comparisons | 10 |
| mut_from_ref | 3 |

| file | hits (lints) |
|---|---|
| peer_mgr.rs | 9 (ptr) |
| rpc_http.rs | 7 (absurd) |
| peer_msgs.rs | 6 (ptr) |
| torrent.rs | 9 (ptr 5, absurd 1, mut_from_ref 3) |
| peer_io.rs | 3 (ptr) |
| announcer_http.rs | 3 (ptr) |
| tr_dht.rs | 2 (ptr) |
| log.rs | 2 (ptr) |
| completion.rs | 2 (absurd) |
| announcer.rs, bitfield.rs, file_posix.rs, interned_string.rs, platform.rs, rpcimpl.rs, utils.rs, variant.rs | 1 each (ptr) |

First look at each:
- not_unsafe_ptr_arg_deref (38, list in the log; same set as BUG-104-lint-hits.txt): likely real defect, class of BUG-104 (safe `pub fn` with raw pointer argument dereferenced; soundness hole, not wrong results today since callers are in-crate/FFI). Not urgent.
- completion.rs:844, 846: `span.begin < 0` on u64; by design (1:1 port of `std::clamp(span.begin, uint64_t{0}, total)`, lower bound is a no-op).
- rpc_http.rs:8796, 10012, 10026, 10153, 10226, 10412, 10413: by design. `MAX_HEADERS_SIZE = usize::MAX` and `MAX_BODY_SIZE = u64::MAX` (rpc_http.rs:7477-7478) make the limit checks always false; this is the upstream "no limit" constant. (Worth a human glance: it means there is no header/body size cap at all.)
- torrent.rs:4041: `secs_left.is_some_and(|s| s <= 0)` on an unsigned value; by design (port of `*secs_left <= 0U`, means == 0).
- torrent.rs:3424, 3433, 3447 (`tr_torrentFindFromId`, `...FromMetainfo`, `...FromMagnetLink`): `&tr_session -> Option<&mut tr_torrent>`. Likely real defect (unsound API: two calls give two aliasing `&mut` to the same torrent, UB when both are used), unclear in practice because callers are single-threaded and use one at a time. Cannot say it cannot wait; flagged as the most serious correctness item. Written with a SAFETY note "tied to the borrow of the session" which does not prevent two live borrows.

No hit that is UB-today, wrong-result or a lost error on a normal path was found.

## Suspicious: 2 hits (libtransmission)

| lint | hits |
|---|---|
| arc_with_non_send_sync | 1 |
| non_canonical_partial_ord_impl | 1 |

| file | hits |
|---|---|
| bandwidth.rs | 1 (:739) |
| net.rs | 1 (:1054) |

Not asked to classify, but: bandwidth.rs:739 `Arc<Node>` where Node is not Send+Sync (single-threaded, deviation bandwidth.002/006; would be a real problem only if the Arc is sent to another thread); net.rs:1054 `partial_cmp` built from `operator_lt` (1:1 port; consistent with Ord only if Ord does the same).
