# P2W3 build-fix layer LC (BFC)

Layer LC (D-060): modules `peer_common`, `peer_socket`, `bandwidth`, `inout`, `cache`, `verify`. No wave-3 tests belong to LC. LD modules (`port_forwarding_natpmp`, `port_forwarding_upnp`, `port_forwarding`, `tr_lpd`, `tr_utp`) stay excluded via `GEN_MODS_EXCLUDE`. `lib.rs` regenerated (70 modules, 33 test modules); `tests/mod.rs` unchanged.

## Result

- `scripts/ci.sh` (`ci-logs/ci-run-p2w3-BFC.log`): **CI PASSED** (fmt, build --all-targets, clippy -D warnings, workspace tests, line-check of 106 translated files, line-check self-test, count-unsafe with 0 MISSING).
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w3-BFC.log`): **402 passed, 0 failed, 9 ignored** (same as BFB).
- pass-compare (`ci-logs/pass-compare-p2w3-BFC.txt`, same 20 files as BFB): **274 expected, 274 passed, 0 failed, 0 missing**, 7 extra (timer-test 4, watchdir-test 2, ip-cache-test 1).

## Changes

Setup:
- `lib.rs` regenerated with `tools/gen-mods` (`GEN_MODS_EXCLUDE=port_forwarding_natpmp,port_forwarding_upnp,port_forwarding,tr_lpd,tr_utp`). `lib.rs` now declares `peer_socket`, `peer_common`, `bandwidth`, `inout`, `cache`, `verify` as real modules.
- `stubs/peer_socket.rs` deleted (`git rm`). Its only user, `net.rs` (`use crate::peer_socket::*;`), now resolves to the translated `peer_socket.rs`; no other reference needed redirecting.
- `stubs/torrents.rs` added (new forward stub `tr_torrents::get`, needed by `cache.cc`, D-060).

Stub extensions (D-022; all members `unimplemented!`, wave-4/5 owners will replace them):
- `stubs/torrent.rs`: `tr_torrent` methods used by LC (id, name, block_loc, block_span_for_file/piece, block_info, block_size, piece_size, piece_count, piece_hash, file_count/size/is_wanted/offset/subpath, find_file, current_dir, error) and `tr_torrent_error`; `tr_logAddErrorTor` macro (torrent.h:1449). DEV torrent.001, torrent.002.
- `stubs/session.rs`: `tr_session` methods used by LC (preallocationMode, isIncompleteFileNamingEnabled, add_file_created, openFiles, setSocketDiffServ, peerCongestionAlgorithm, peerLimit) and `cache: Option<Box<Cache>>`. DEV session.001.
- `stubs/peer_io.rs`: `tr_peerIo` type and the six members bandwidth.rs calls. DEV peer_io.001.
- `stubs/peer_mgr.rs`: `tr_swarm` type and `tr_swarmGetStats`. DEV peer_mgr.001.

Translation fixes (all `compile`, each with a `// [deviation: id]` anchor):
- `bandwidth.rs`: `TR_ASSERT_MSG` byte-string message. DEV bandwidth.001.
- `shim/random.rs`, `shim/mod.rs`: `shim::shuffle` (libstdc++ `__shuffle` over `tr_urbg<size_t>`), re-exported. DEV shim.random.001.
- `cache.rs`: `Values::to_string__2()` instead of the ambiguous 2-argument `to_string`. DEV cache.003.
- `inout.rs`: missing `open_files`/`file_piece_map` imports; `get` calls use the translated 6-argument overload `get__2`; `tr_pathbuf::new__2` takes byte slices; `openFiles()` held as a raw pointer across the call (SAFETY notes); `*tor.piece_hash()`. DEV inout.003.
- `verify.rs`: `info_hash` via `.base`; `time_point_cast` replaced by `duration_cast` of `time_since_epoch`; flag OR via `.0`; `sha.add(ptr, len)`; worker pointer captured before the mutex borrow and passed by whole-struct capture. DEV verify.001.
- `peer_common.rs`: `tr_session` import; `test(piece as usize)`. DEV peer_common.001.
- `peer_socket.rs`: `InBuf`/`OutBuf` as `dyn BufferWriter`/`dyn BufferReader`; trace macro calls `display_name()`; `utp_write` pointer cast. DEV peer_socket.003.

Counts: 13 DEV entries added (`bandwidth.001`, `cache.003`, `inout.003`, `verify.001`, `peer_common.001`, `peer_socket.003`, `shim.random.001`, `torrent.001`, `torrent.002`, `session.001`, `peer_io.001`, `peer_mgr.001`, `torrents.001`). Anchor count per id varies (inout.003 has 8 sites; verify.001 has 8).

## Open problems (not fixed here)

- The stub members added for LC (torrent, session, peer_io, peer_mgr, torrents) are `unimplemented!`. No LC test exists, so CI does not exercise them; behaviour of LC code that calls them (cache, inout, peer_socket, bandwidth) is unverified until waves 4-5 replace the stubs.
- `inout.003` and `verify.001` bundle several sub-changes under one id each; the DEV reasons list them. A reviewer may want them split.
- Review findings are not applied (step 6), except where needed to compile.
