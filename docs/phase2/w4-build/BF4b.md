# P2W4 build-fix sub-wave 4b (BF4b)

Modules (new real files): `peer_io` (reassembled from T4b-1 `peer_io.h.01` and T4b-2 `peer_io.cc.01`, parts already deleted in 307cd68), `webseed` (T4b-3). No 4b test (D-074). Expected pass-list cases unchanged: 293.

## Result

- `scripts/ci.sh` (`ci-logs/ci-run-p2w4-BF4b.log`): **CI PASSED** (fmt, build, clippy -D warnings, workspace tests, line-check of 116 translated files, line-check self-test, count-unsafe with 0 MISSING).
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w4-BF4b.log`): **421 passed, 0 failed, 9 ignored** (same as 4a; no new tests).
- `cargo test --workspace` (sum of `test result` lines in the CI log): **470 passed, 0 failed, 9 ignored**.
- pass-compare (`ci-logs/pass-compare-p2w4-BF4b.log`, the 33 files of BF4a): **293 expected, 293 passed, 0 failed, 0 missing**, 7 extra (timer-test 4, watchdir-test 2, ip-cache-test 1; as before).
- `scripts/count-unsafe.sh` (`ci-logs/count-unsafe-p2w4-BF4b.txt`): unsafe 1604 / SAFETY 1591 / MISSING 0. The unsafe-minus-SAFETY gap of 13 is the same as at 4a; the increase since 4a (+82 / +82) is the two new modules, each unsafe with its own note.
- `scripts/count-stubs.sh` (`ci-logs/count-stubs-p2w4-BF4b.txt`): 6 stub files, 267 forward-stub items (4a: 7 files, 261 items). `stubs/peer_io.rs` removed.
- `tools/gen-mods/gen_mods.py --check`: passes (83 modules, 35 test modules). `lib.rs` now declares `peer_io` and `webseed` as real modules.

## Changes

Setup:
- `git rm crates/libtransmission/src/stubs/peer_io.rs` (superseded). `tools/gen-mods` regenerated `lib.rs`. Users already import the real module by path (`serializer.rs`, `tr_utp.rs` use `crate::peer_io::*`); `stubs/session.rs` names `crate::peer_io::tr_preferred_transport`. Nothing else pointed at the stub.

Compile fixes (all recorded as DEV, `// [deviation: id]` above the code):
- `peer_io.rs`: nothing else; the field change below is rule-mandated (no DEV).
- `webseed.rs` `makeUrl`: `shim::copy` is `unsafe` (writes through the output iterator); wrapped with SAFETY (`webseed.004`).
- `webseed.rs` `tr_webseed_task::request_next_chunk`: `let (a, b) = tor.file_offset(..)` on the struct `tr_file_piece_map__offset_t`; rewritten as field reads (`webseed.003`).
- `webseed.rs` `request_next_chunk`: `file_subpath(..).as_slice()` (no such method on `tr_interned_string`; the stub signature is kept because `inout.rs` calls `.sv()`) changed to `.sv()` (`webseed.005`).
- `webseed.rs` header: `use std::collections::BTreeSet;` after the `#include <set>` tag line (mapping of `std::set`, same form as `peer_io.rs` VecDeque; no DEV).

Forward stubs (D-022, W5/W4 replaces them):
- `stubs/torrent.rs` (`torrent.004`): `bandwidth` (non-const, OVERLOADS ordinal 1) and `bandwidth__2` (const), `is_running`, `is_done`, `has_block`, `byte_loc`.
- `stubs/session.rs` (`session.003`): `unique_lock(&self) -> shim::RecursiveGuard`, `preferred_transports(&self) -> &Vec<tr_preferred_transport>`, `event_base(&self) -> *mut tr_libevent_sys::event_base`, `run_in_session_thread<F: FnOnce()>`, `fetch(&self, tr_web__FetchOptions)`.
- `stubs/peer_mgr.rs` (`peer_mgr.002`): `impl tr_peer { fn new(&tr_torrent) }` (the ctor is declared in peer-common.h:208 and defined in peer-mgr.cc:1276, so it belongs to the 4f stub), `tr_peerMgrGetNextRequests(*mut tr_torrent, &tr_peer, usize) -> Vec<tr_block_span_t>`. Added the `torrent` and `transmission` imports.

Rule-mandated corrections (no DEV, not deviations):
- `peer_io.rs` struct field `bandwidth_: tr_bandwidth` became `Box<tr_bandwidth>`: `tr_bandwidth::new` returns a Box that registers its own address with its parent, and R4.8 says a field of a this-escaping class is a `Box` (T4b-2 problem 2).
- `bandwidth.rs` `set_parent`: private to bandwidth, called from peer-io.cc; R2.3 says private members named by another `.rs` are `pub(crate)` (T4b-2 problem 3).
- `transmission.rs` `tr_block_span_t`: `#[derive(Default)]`. `resize(max_spans)` value-initialises the vector, so the implicit default needs the Default glue of R4.8.

Withdrawn: `peer_io.001` and `peer_io.002` (their stub file is deleted; the tags went with it), recorded as WITHDRAWN in DEVIATIONS.md.

## DEV ids added

- `torrent.004` (compile), `session.003` (compile), `peer_mgr.002` (compile): forward-stub members.
- `webseed.003` (compile), `webseed.004` (compile), `webseed.005` (compile): translation fixes above.
- WITHDRAWN `peer_io.001`, `peer_io.002`.
- No replaced-library or UB ids added.

## Failure classes (initial build, 28 errors, then cascades)

- Missing forward-stub members (E0599/E0425, 22 sites): session (`unique_lock`, `preferred_transports`, `event_base`, `run_in_session_thread`, `fetch`), torrent (`bandwidth`, `is_running`, `is_done`, `has_block`, `byte_loc`), peer_mgr (`tr_peerMgrGetNextRequests`, `tr_peer::new`).
- Translation errors in webseed (E0433/E0425 `BTreeSet` import; E0308 structured binding of a struct; E0133 `shim::copy` unsafe; E0599 `as_slice` on `tr_interned_string`).
- Visibility/type in peer_io (E0624 `set_parent` private; E0308 `bandwidth_` by value vs Box).
- Default bound: `tr_block_span_t: Default` (E0277), found after the first pass.
- Test failures: none (the 4b modules have no test). All earlier tests pass unchanged; no test, assertion or expected value touched.

## Rulebook problems

- `docs/rulebook/control-types.md` (R4.10 "Structured binding → `let (a, b) = f();`"): silent on a structured binding of a struct (not a tuple). Translator must read fields; the rule text reads as a tuple pattern only. (webseed.rs:1131)
- `docs/rulebook/classes-ctors.md` (R4.5 data-bearing base; carried from T4b-3): not changed here.

## Notes

- Scratch: `/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad/BF4b/` (build logs).
- Cargo runs were foreground and under the `cargo.lock` mkdir lock (D-064).
- `tools/pass-compare` needs the file list through a bash word split (zsh passes one argument); the list is the 33 files of the BF4a log.
- Not done (COORD): LEDGER rows for `peer_io` and `webseed` (owner P2W4), R4b review.
