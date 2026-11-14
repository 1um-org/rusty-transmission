# P2W4 build-fix sub-wave 4a (BF4a)

Modules (new real files): `session_id`, `stats`, `session_alt_speeds`, `torrent_queue`, `torrents`, `completion`. Tests: `session_alt_speeds_test` (3 pass-list cases), `completion_test` (16). Expected 19 new cases; 274 + 19 = 293.

## Result

- `scripts/ci.sh` (`ci-logs/ci-run-p2w4-BF4a.log`): **CI PASSED** (fmt, build, clippy -D warnings, workspace tests, line-check of all translated files, line-check self-test, count-unsafe with 0 MISSING).
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w4-BF4a.log`): **421 passed, 0 failed, 9 ignored** (W3 was 402; +19).
- `cargo test --workspace` (sum of `test result` lines in the CI log): **470 passed, 0 failed, 9 ignored**.
- pass-compare (`ci-logs/pass-compare-p2w4-BF4a.log`, the 31 files of BFD plus `completion-test.cc` and `session-alt-speeds-test.cc`): **293 expected, 293 passed, 0 failed, 0 missing**, 7 extra (timer-test 4, watchdir-test 2, ip-cache-test 1; as before).
- `scripts/count-stubs.sh` after this sub-wave: 7 stub files, 261 forward-stub items.

## Changes

Setup:
- `tools/gen-mods/gen_mods.py` run without excludes (all modules present in `src/` and `src/tests/` are translated). `lib.rs` (+33 lines: six new modules, `torrents` now the real module) and `tests/mod.rs` (+`completion_test`, `session_alt_speeds_test`) regenerated. No `GEN_MODS_EXCLUDE` needed.
- `stubs/torrents.rs` deleted (`git rm`): the real `torrents.rs` provides `tr_torrents` (`get` etc.). Its only user, `cache.rs` (`use crate::torrents::*;`), resolves to the real module; it compiled unchanged.

Compile fixes:
- `session_alt_speeds.rs:145-160` (`session_alt_speeds.001`-style fix recorded as `session_alt_speeds.003`): doubled commas `,,` in the `Fields` tuple type and value (12 lines, a translation typo, syntax error). Single commas now; the `Field { key, _phantom }` values are unchanged. The const is written as in `serializer_tests.rs`.
- Stub extension `stubs/torrent.rs` (D-022/D-037; `torrent.003`): `tr_torrent::info_hash(&self) -> &tr_sha1_digest_t`, `piece_is_wanted(&self, piece)`, `obfuscated_hash_equals(&self, test)`, all `unimplemented!`. Needed by `torrents.rs` and `completion.rs`. Wave 5 (torrent.cc) replaces them.

No change to any test, assertion or expected value.

## DEV ids

- `session_alt_speeds.003` (compile): Fields tuple comma typo.
- `torrent.003` (compile): stub members info_hash, piece_is_wanted, obfuscated_hash_equals.
- `WITHDRAWN torrents.001`: the stub file it tagged is deleted; no tag remains in code.

No UB ids added.

## Failure classes (initial build of the tests, 9 error sites in the lib)

- Code translation error (1 site): `session_alt_speeds.rs:146-151` `,,` typo; this also made `Fields` unresolved (2 E0599 sites, consequence only).
- Missing forward-stub members (6 sites, E0599): `info_hash` x4 in `torrents.rs`, `piece_is_wanted` x1 in `completion.rs`, `obfuscated_hash_equals` x1 in `torrents.rs`. Forward-stub gap (D-022), fixed in the stub.
- Test failures: none. No test translation error and no replaced-library difference was found.

## Stub changes (summary)

- Deleted: `crates/libtransmission/src/stubs/torrents.rs`.
- Extended: `crates/libtransmission/src/stubs/torrent.rs` (3 members, `torrent.003`).
- Not touched: `stubs/session.rs`, `stubs/peer_io.rs`, `stubs/peer_mgr.rs`, `stubs/torrent_magnet.rs`, `stubs/torrent_ctor.rs`, `stubs/rpcimpl.rs`.

## Rulebook problems

None new.

## Notes

- Build-fix ran cargo under the `cargo.lock` mkdir lock, foreground only.
- Git: pathspec commit of the files above.
