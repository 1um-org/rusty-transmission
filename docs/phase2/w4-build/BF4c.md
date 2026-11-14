# P2W4 build-fix sub-wave 4c (BF4c)

Modules (new real files): `handshake` (reassembled from T4c-1 `handshake.h.01`, T4c-2 `handshake.cc.01`, T4c-3 `handshake.cc.02`; parts deleted in 5ff223d) and `torrent_magnet` (T4c-4). No 4c test (`handshake-test` is W5, D-083). Expected pass-list cases unchanged: 293.

## Result

- `scripts/ci.sh` (`ci-logs/ci-run-p2w4-BF4c.log`): **CI PASSED** (fmt, build, clippy -D warnings, workspace tests, line-check of translated files, line-check self-test, count-unsafe with 0 MISSING).
- `cargo test --workspace` (`ci-logs/cargo-test-p2w4-BF4c.log`, sum of `test result` lines): **470 passed, 0 failed, 9 ignored**.
- pass-compare (`ci-logs/pass-compare-p2w4-BF4c.log`, the 33 files of BF4b): **293 expected, 293 passed, 0 failed, 0 missing**, 7 extra (as before).
- line-check (`handshake.rs`, `torrent_magnet.rs`): both **OK** (`handshake.rs` 2 sections, 1235 lines; `torrent_magnet.rs` 2 sections, 467 lines).
- `scripts/count-unsafe.sh` (`ci-logs/count-unsafe-p2w4-BF4c.txt`): unsafe 1714 / SAFETY 1700 / MISSING 0. The unsafe-minus-SAFETY gap is 14 (BF4b: 13); not analysed further here.
- `scripts/count-stubs.sh` (`ci-logs/count-stubs-p2w4-BF4c.txt`): 5 stub files, 274 forward-stub items (BF4b: 6 files, 267). `stubs/torrent_magnet.rs` removed (2 items); 9 items added to `stubs/torrent.rs` and `stubs/session.rs` (see below).
- `tools/gen-mods/gen_mods.py`: run; `lib.rs` now declares `handshake` and `torrent_magnet` as real modules (`torrent_magnet` no longer `#[path = "stubs/torrent_magnet.rs"]`).

## Changes

Setup:
- `git rm crates/libtransmission/src/stubs/torrent_magnet.rs` (superseded, D-074/D-083). Users re-pointed: `lib.rs` (generated) and the `use crate::torrent_magnet::*` imports in `stubs/session.rs` and `stubs/torrent.rs` now name the real module. No other user needed a change.

Compile fixes (all recorded as DEV `compile`, `// [deviation: <id>]` above the code):
- `handshake.rs`: `use crate::shim::milliseconds;` (the timeout start in the ctor; `handshake.200`). `// SAFETY:` lines added above 13 unsafe sites that had none (the `tr_logAddTraceHand` macro body, the four `read_*` dispatch calls in `can_read`, the `Box::from_raw` return in the ctor). These are notes only, no code change, so no DEV entry.
- `torrent_magnet.rs`:
  - `use crate::session::*;` (`torrent_magnet.100`).
  - `use super::*;` inside `mod set_metadata_piece_helpers` (`torrent_magnet.101`).
  - `div_ceil`: `libc::lldiv` does not exist in the libc crate; `/` and `%` used (`torrent_magnet.102`).
  - `top.try_emplace(key, val)` with `val: &Vec<u8>` now passes `val.as_slice()`, 3 sites (`torrent_magnet.103`).
  - `tm.announce_list__2()`, `tm.webseed_count()`, `tm.webseed(i)` through the base `tm.base` (inheritance, as `torrent_metainfo.rs` does) (`torrent_magnet.104`).
  - `tr_sha1::digest` argument as a 1-tuple of `as_slice()` (`torrent_magnet.105`).
  - `use_new_metainfo`: `error` parameter `mut` so `as_deref_mut()` can write through it (`torrent_magnet.106`).
- `torrent_magnet.rs` `tr_torrent::set_metadata_piece` and the other members: unchanged (their compile errors were all stub members, below).

Forward stubs (D-022/D-037; W5 replaces them):
- `stubs/torrent.rs` (`torrent.005`): field `metadata_download_: Option<Box<tr_metadata_download>>` on `tr_torrent`; methods `has_metainfo`, `info_dict_size`, `info_dict_offset`, `torrent_file`, `magnet_file`, `magnet`, `metainfo`, `set_metainfo`; macros `tr_logAddDebugTor` and `tr_logAddWarnTor` (`#[macro_export]`, same form as `tr_logAddErrorTor`, expand to `tr_logAddDebug!` / `tr_logAddWarn!` with `.name()`).
- `stubs/session.rs` (`session.005`): `tr_session::torrents(&self) -> &tr_torrents` and `tr_session::queue_session_thread(session: *mut tr_session, func)`.
- Not stubbed (the translated `torrent_magnet.rs` defines them): `use_new_metainfo`, `on_have_all_metainfo`, `set_metadata_piece`, `get_next_metadata_request`, `get_metadata_percent`, `use_metainfo_from_file`, `maybe_start_metadata_transfer`, `get_metadata_piece`.

## DEV ids added (DEVIATIONS.md)

- `handshake.200` (compile): `milliseconds` import.
- `torrent_magnet.100` to `torrent_magnet.106` (compile): see above.
- `torrent.005` (compile): forward stub members and macros of `tr_torrent`.
- `session.005` (compile): forward stub members of `tr_session`.
- UB: none added (UB-handshake-101/102 and UB-torrent_magnet-001 from the translators are unchanged).

## Failure classes (initial build, `torrent_magnet` 41 errors, `handshake` 1 error)

- Missing forward-stub members of `tr_torrent` (E0599/E0609, about 25 sites): `metadata_download_`, `has_metainfo`, `info_dict_size`, `info_dict_offset`, `torrent_file`, `magnet_file`, `magnet`, `metainfo`, `set_metainfo`.
- Missing `tr_session::torrents` and `tr_session` path (module not imported).
- Missing macros `tr_logAddDebugTor`, `tr_logAddWarnTor` (3 sites).
- Names used inside `mod set_metadata_piece_helpers` not imported (`tr_variant`, `TR_KEY_*`, `tr_torrent_metainfo`): about 11 sites.
- Base-class members on `tr_torrent_metainfo` (3 sites), `&Vec<u8>` as a variant value (3 sites), `&Vec<u8>` as a sha1 argument (1 site), `libc::lldiv` (2 sites), `mut` binding (1 site).
- `handshake`: `milliseconds` unresolved (1 site); no further errors after it.
- Tests: none failing; no test, assertion or expected value touched.

## Rulebook problems

- `RULEBOOK.md` (tuple/struct members): inherited members of a base class (`tr_torrent_metainfo : tr_magnet_metainfo`) have no rule row for call sites; `torrent_metainfo.rs` uses `.base.`, `torrent_magnet.rs` now does the same. Not changed here.
- `libc` crate lacks `lldiv` (R4.26 libc names); the rule should say what to do when the C function is absent (replaced by `/` and `%`, DEV `torrent_magnet.102`).
- Carried from T4c-1/T4c-2/T4c-3/T4c-4 notes (not changed here, for the COORD): drop order of `tr_handshake` (gap), `std::tuple_size_v`, const-generic array length, `auto const& info_hash` copy (DEV `handshake.114`/`handshake.152`), `decltype(x){}`, `Foo{}` without `new()`, `std::lldiv` ambiguity, `shim::slice_from_raw_parts` not present, `std::copy_n` into a Vec, `auto x = f().ref_returning()`.

## Notes

- Cargo runs were foreground under the `cargo.lock` mkdir lock (D-064), via `scripts/dev.sh` (host `cargo build` fails: the host lacks `cmake`; the docker image is the build environment).
- `tools/pass-compare` needs the file list through a bash word split (zsh passes one argument); the list is the 33 files of the BF4b log.
- Not done (COORD): LEDGER rows for `handshake` and `torrent_magnet` (owner P2W4), R4c review (review-fix on sonnet/low per D-083).
- Scratch: `/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad/` (build logs `b1.txt`..`b4.txt`).
