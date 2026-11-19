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
