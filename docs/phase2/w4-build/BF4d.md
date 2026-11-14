# P2W4 build-fix sub-wave 4d (BF4d)

Module: `peer_msgs` (`crates/libtransmission/src/peer_msgs.rs`, reassembled in D-051 from 7 translator parts, T4d-1..T4d-7). Registered by `tools/gen-mods` (`lib.rs`, `#[macro_use] pub mod peer_msgs;`). Expected pass-list cases unchanged: 293 (no peer_msgs test in W4, D-083).

## Result

- `scripts/ci.sh` (`ci-logs/ci-run-p2w4-BF4d.log`): **CI PASSED** (fmt, build, clippy -D warnings, workspace tests, line-check of translated files incl. `peer_msgs.rs`, line-check self-test, count-unsafe with 0 MISSING).
- `cargo test --workspace -- --test-threads=1` (`ci-logs/cargo-test-p2w4-BF4d.log`, sum of `test result` lines): **470 passed, 0 failed, 9 ignored** (same as BF4c).
- pass-compare (`ci-logs/pass-compare-p2w4-BF4d.log`, the 33 files of BF4c): **293 expected, 293 passed, 0 failed, 0 missing**, 7 extra (as before).
- line-check `crates/libtransmission/src/peer_msgs.rs`: **OK** (2 sections, 2417 lines by the tool's count). No `//|` or `//@` line touched.
- `scripts/count-unsafe.sh` (`ci-logs/count-unsafe-p2w4-BF4d.txt`): unsafe 1824 / SAFETY 1814 / MISSING 0. Gap 10 (BF4c: 14).
- `scripts/count-stubs.sh` (`ci-logs/count-stubs-p2w4-BF4d.txt`): 5 stub files, 313 forward-stub items (BF4c: 274). Added: `stubs/peer_mgr.rs` +~17 items (struct, 11 methods, tr_pex impls, consts, 2 fns, to_compact__2), `stubs/torrent.rs` +16 (macro + 15 methods), `stubs/session.rs` +8 methods.
- `tools/gen-mods/gen_mods.py`: run; `lib.rs` declares `peer_msgs` as a real module.

## Build errors (initial)

- First pass (resolution): 40 errors (missing `sv!` in scope, `tr_peer_info`, `tr_peerMgr*`, `VecDeque`, `set_difference`, `TR_PEERS_CONNECTED`, `tr_error`, `SharedPtr`, `tr_logAddTraceTor`, duplicate `c_void`, trait method names `base`/`base_mut`).
- Second pass (type check): 350 errors, mostly missing stub members: about 110 "no method" errors on `tr_torrent` (15 names), `tr_session` (8 names), `tr_peer_info` (11 names), plus `weak_this` missing (3), `user_agent` inherited (about 45 sites, via the logging macro), and about 20 type mismatches.
- Last errors: `&[u8]` not a `tr_peerMsgsImpl__Arg`, unsafe call sites, `dyn` pointer cast in `did_write`, two-phase borrow in the bitfield publish, the `peer_id` default comparison.
- Post-fix: `cargo build -p libtransmission` clean; then fmt (stub files only), then 39 `unsafe` lines given a `// SAFETY:` note (count-unsafe MISSING).

## Changes per area

Imports and helpers (`peer_msgs.rs`):
- `use std::collections::VecDeque;`, `use crate::error::*;`, and `use crate::sv;` in `mod BtPeerMsgs` (`sv!` is the crate macro of `shim/strings.rs`). Duplicate `use std::ffi::c_void;` of the part-2 preamble removed. (400, 407)
- `set_difference` local helper over sorted slices (C++ `operator<`); the shim has no `set_difference`. Both call sites now call the helper. (401)

Class (`tr_peerMsgs`, `tr_peerMsgsImpl`):
- Concrete impl of `tr_peerMsgs__virtual` names its methods `base_peer_msgs` / `base_peer_msgs_mut` (T4d-1 decision, RULEBOOK R4.5); `base()` stays `tr_peer__virtual`'s. (420)
- `weak_this: shim::WeakPtr<dyn tr_peerMsgs__virtual>` field, `WeakPtr::new()` in the ctor, set in `create()`. (404)
- `io_` as `shim::SharedPtr<tr_peerIo>`. (419)
- `publish` passes `self as *mut tr_peerMsgsImpl as *mut dyn tr_peerMsgs__virtual` (was the base field address). (421)
- `did_write` takes the object pointer from `vmsgs` (the `dyn` strong handle cannot be cast). (413)
- Logging macro: text via `AsRef<[u8]>` (417); user agent through `.base` (418).
- Call sites: `protocol_send_request(&peer_request {..})` (409); `reqq().into()` (410); `UT_PEX_ID.0` / `UT_METADATA_ID.0` (411); `added_f as *const u8` in `from_compact_ipv4/6` (412); `have_ptr` taken before `self.publish` (414); `peer_id != [0u8; 20]` (415); `to_compact__2` calls in `unsafe` with SAFETY (416).
- `impl tr_peerMsgsImpl__Arg for &[u8]` (406).
- SAFETY notes above 39 `unsafe` sites that had none (no DEV entry: notes only).

Forward stubs (D-022/D-037; W5 and the peer-mgr/session/torrent translations replace them):
- `stubs/peer_mgr.rs` (402): `tr_peer_info` (opaque struct, methods), `tr_pex` PartialEq/PartialOrd (unimplemented; upstream `operator<` at peer-mgr.h:663), `tr_pex::to_compact__2` (raw-receiver unsafe form), `TR_PEERS_CONNECTED`/`TR_PEERS_INTERESTING`, `tr_peerMgrAddPex`, `tr_peerMgrGetPeers`.
- `stubs/torrent.rs` (403): `tr_logAddTraceTor` macro (`#[macro_export]`, expands to `tr_logAddTrace!`); `tr_torrent` members `client_can_download`, `is_public`, `allows_pex`, `is_private`, `uses_session_limits`, `uses_speed_limit`, `speed_limit`, `has_piece`, `has_all`, `has_none`, `create_piece_bitfield`, `ensure_piece_is_checked`, `piece_loc`, `block_last_loc`, `total_size`. Inherited members of the upstream class are not reachable from this stub struct (no `base` field); they are stubbed directly.
- `stubs/session.rs` (405): `tr_session` members `allowsDHT`, `udpPort`, `reqq` (u16), `encryptionMode`, `global_address`, `advertisedPeerPort`, `active_speed_limit`, `maybe_add_dht_node`.

## DEV ids added (DEVIATIONS.md, `compile`)

- `peer_msgs.400` to `peer_msgs.421` (21 rows; ids 408 and 418 share a line with 417 or are unused; see the rows). Stub rows: 402, 403, 405. All tags are `// [deviation: peer_msgs.NNN]` in the code.
- UB: none added.
- The translator ids `peer_msgs.050`, `.150`, `.300`..`.306` are unchanged.

## Not done / carried (for COORD)

- Upstream line numbers in the new DEV rows are the function, not the exact `peer-msgs.cc` line (except 404, 413 at 2209).
- Stub semantics: `tr_pex` comparison and `set_connected` etc. panic when reached (`unimplemented!`). No test reaches them in W4.
- Rulebook: no row says how to name the base accessors of a concrete class that inherits from a polymorphic base (`base()` clash). T4d-1 chose `base_peer_msgs`; RULEBOOK R4.5 has no explicit row.
- `tr_torrent` / `tr_session` inheritance: the stubs have no `base` field, so inherited members are stubbed on the struct instead of reached via `.base.` (R4.2.8). Revisit when the torrent/session translations land.
- LEDGER rows for `peer_msgs`: not updated here (COORD).

## Notes

- Cargo runs were foreground under the `cargo.lock` mkdir lock (D-064), via `scripts/dev.sh` / `scripts/ci.sh` (host cargo fails: no `cmake`).
- `cargo fmt --all` was run once; it changed only the three stub files with new code.
- Scratch: `/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad/` (build logs `b1.txt`..`b5.txt`, `ci1.txt`..`ci3.txt`).
