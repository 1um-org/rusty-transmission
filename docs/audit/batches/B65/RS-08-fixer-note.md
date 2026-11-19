# B65 RS-08 fixer note (metainfo, non-rewritten modules)

Done:
- Dropped `#[repr(C)]` on 16 Rust-only types: magnet_metainfo (1), torrent_magnet (2), torrent_files (3), file_piece_map (5), block_info (2), verify (1), makemeta (2). No extern "C" use; compiler clean.
- makemeta.rs: `is_legal_piece_size` uses `u32::is_power_of_two` (result identical under `x >= MinSize`); `default_piece_size` uses `f64::clamp(14.0, 24.0)`.

Skipped (reason):
- All other items (Option/Result out-params, `while`->`for`, `__2` renames, `parseHash`/`&dn=`/`&tr=`/`&ws=` helpers, `is_some()+unwrap()` pairs, merging `impl` blocks, `CompareToSpan` removal, `file_func_t`, ReservedPrefixes derivation, duplicate imports, makemeta dead else / open-file block, torrent_magnet triple `if`): these modules are line-by-line `//|` mirrors; each change either replaces/reorders `//|` interleaved lines or needs caller churn across files outside this list. Left for a rewrite/DC unit.
- verify `remove()` `BTreeSet::retain`: would remove all matching nodes, the current rebuild removes only the first match (verify.004 gap tag); behaviour change, skipped. `Option<Box<dyn Mediator>>` always Some: spans `//|` lines, skipped.
- `parseMagnet`/`verify_torrent`/`blocking_make_checksums` hot-spot splits: review gives no split; `//|` order forbids.

Unsafe: untouched in all seven modules (0 removed, 0 moved, 0 added).

Tests (linux container, log ci-logs/gr-B65-RS-08-after.log): check --workspace --all-targets ok; clippy -D warnings ok; fmt ok; lib magnet 15, metainfo 31, makemeta 18, verify 7, torrent_files 13, file_piece_map 6, block_info 9 passed; crates/utils tests all pass (create.rs untouched). Line check `git diff 07a54259 | grep '^[-+] *//[|@]'` empty. No behaviour change, no DEV row.

## Fix round 1 (review rs08-review1)
Done: (1) `#[repr(C)]` dropped on `tr_torrent_metainfo` (no transmute/size_of/extern use). (2) `tr_torrent_metainfo__BasenameFormat` is now a `#[repr(u8)] enum` (Hash=0, NameAndPartialHash=1); `migrate_file`/`remove_file` share one `legacy_and_current_filenames` helper over both formats. Golden test `basename_format_tests` (file names per format, migrate and remove outcomes) written first and passed on the old code (`ci-logs/gr-B65-RS-08-fix1-before.log`), passes after. (3) `is_some_and`, `Option::map`, `contains` replacing is_some()+unwrap() and `position().is_some()` (torrent_files x5), `parsed.is_none()` (magnet_metainfo), `info.is_none()` (makemeta). (4) `while` -> `for`: makemeta webseeds and files, file_piece_map max-priority scan. (5) `parseHash` = `tr_sha1_from_string(sv).or_else(|| parseBase32Hash(sv))`. (6) torrent_magnet one `put_nonempty` closure for comment/source/creator. (7) file_piece_map duplicate imports and unused `c_char`/`c_void` removed. Nit: variant `sorted_entries` uses stable `sort_by_key` (keys unique, same order).
Skipped: none of the listed items. `//|`/`//@` line check empty.
Unsafe: untouched (0 removed, 0 moved, 0 added) in all modules.
Tests (linux container, `ci-logs/gr-B65-RS-08-fix1-after.log`): check --workspace --all-targets ok; clippy -D warnings ok; fmt ok; lib basename_format 2, magnet 15, metainfo 33, makemeta 18, torrent_files 13, file_piece_map 6, verify 7, variant 52 passed; utils tests all pass. No behaviour change, no DEV row.
