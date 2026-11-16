# crates/libtransmission/src/makemeta.rs
lines: 1169 | unsafe: 5

## BUG?
- crates/libtransmission/src/makemeta.rs:80,85 — the worker thread dereferences a raw `self as *mut Self` with no lifetime tie to the returned future, so dropping the builder before the future resolves is UB.
- crates/libtransmission/src/makemeta.rs:99,110,791,794,926 — `checksum_status()` and `cancel_checksums()` read/write `checksum_piece_` and `cancel_` from the caller thread while the worker writes/reads them unsynchronized (plain integer/bool, not atomics), a data race.
- crates/libtransmission/src/makemeta.rs:488,629 — `size as usize` in `TorrentFile::new` truncates a u64 file size on 32-bit targets before it is widened back to u64.
- crates/libtransmission/src/makemeta.rs:749,897 — `wrapping_mul` sizes the `hashes` buffer, so on overflow the unchecked 20-byte copy at 897 writes past the allocation.
- crates/libtransmission/src/makemeta.rs:896-899 — the digest write relies only on `TR_ASSERT!(piece_index < piece_count)` at 797, which is debug-only, so release builds have no bounds check.
- crates/libtransmission/src/makemeta.rs:816-821 — `tr_sys_file_read`'s result is discarded (`let _ =`) and a partial read with `n_read > 0` can leave `error` set while the function still returns `true` at 943; the p6 guard at 821 covers only `n_read == 0` (mirrors UB-makemeta-001).
- crates/libtransmission/src/makemeta.rs:843 — `(left_in_piece as u64).wrapping_sub(n_read)` hides an underflow that would mean the read returned more bytes than requested; this should be asserted, not wrapped.
- crates/libtransmission/src/makemeta.rs:1146 — `save` writes the `benc` output without checking for failure, so the empty Vec returned at 977 (with error set at 971-972) is still passed to `tr_file_save__2`; may create an empty .torrent file (mirrors upstream, verify `tr_file_save__2`).
- crates/libtransmission/src/makemeta.rs:1073 — `&subpath[base.len()+1..]` panics if a stored path is shorter than the prefix, and nothing checks that the path starts with `base` (C++ `remove_prefix` is unchecked UB instead).

## UNSAFE
- crates/libtransmission/src/makemeta.rs:85 — removable-with-refactor (move `cancel_`/`checksum_piece_` into shared atomics behind an `Arc`, and hand the worker an owned handle instead of `self as *mut Self`) — the worker dereferences a raw pointer to the builder with no lifetime tie.
- crates/libtransmission/src/makemeta.rs:839,887 — removable-with-refactor (track the fill position as a `usize` and slice `buf`) — pointer `add`/`offset_from` into `buf` exist only to track the fill position.
- crates/libtransmission/src/makemeta.rs:896,912 — removable-with-refactor (write digests via `hashes.chunks_exact_mut(20)` or index arithmetic) — a raw copy plus pointer-offset check of a manual cursor into `hashes`.

## RUSTIFY
- crates/libtransmission/src/makemeta.rs:726,952,1144 — `tr_error*` out-param plus `bool`/empty-Vec return; return `Result<_, tr_error>` instead.
- crates/libtransmission/src/makemeta.rs:204 — `anonymize()` returns `&bool`; return `bool` by value.
- crates/libtransmission/src/makemeta.rs:214,264,294,304,324 — getters return `&Vec<u8>` / `&Vec<Vec<u8>>`; return `&[u8]` / `&[Vec<u8>]`.
- crates/libtransmission/src/makemeta.rs:818,891,1114 — raw pointer plus length passed to `tr_sys_file_read`, `sha.add`, and `tr_variant::make_raw`; pass slices where the callee allows.
- crates/libtransmission/src/makemeta.rs:1000-1003 — manual `while` copy-with-clone of webseeds; use `iter().map(...).collect()`.
- crates/libtransmission/src/makemeta.rs:1061-1095 — manual `while i < n_files` with `wrapping_add`; use `for i in 0..n_files`.
- crates/libtransmission/src/makemeta.rs:1083 — manual token loop via `tr_strv_sep__4`; use `split` if the helper's empty-token semantics match (verify first).
- crates/libtransmission/src/makemeta.rs:342-346 — `1024u32.wrapping_mul(16)` and hand-rolled `(x & (x-1)) == 0`; use `16 * 1024` and `x.is_power_of_two()`.
- crates/libtransmission/src/makemeta.rs:1163 — if-chain clamp; use `exp.clamp(14.0, 24.0)`.
- crates/libtransmission/src/makemeta.rs:384,511 — `#[repr(C)]` on Rust-only structs holding `Vec`s; drop unless C++ reads the layout.
- crates/libtransmission/src/makemeta.rs:590,598,629 — `if !info.is_some()` followed by `info.as_ref().unwrap()` twice; use `let Some(info) = info else { return };`.
- crates/libtransmission/src/makemeta.rs:678-699 — `new` fills dummy defaults and then overwrites `files_`/`block_info_`; compute them first and construct once.

## DRY / YAGNI / KISS
- crates/libtransmission/src/makemeta.rs:69,96,107,127,138,148,161,171,181,193 — each method sits in its own `impl tr_metainfo_builder` block (about 40 blocks); merge into one impl.
- crates/libtransmission/src/makemeta.rs:496-540 — `operator_lt` duplicates `Ord::cmp`; collapse to `lowercase_.cmp(..).then_with(|| subpath_.cmp(..))` and drop the helper.
- crates/libtransmission/src/makemeta.rs:776-780,864-870 — duplicated open-file call (path build plus flags); extract a helper.
- crates/libtransmission/src/makemeta.rs:606-618 — `if !subpath.is_empty()` is always true because :554 returns on empty subpath, so the `else` branch (614-616) is dead; hoist the remaining branch.
- crates/libtransmission/src/makemeta.rs:254-258 — TEST-ONLY: `name()` has no production caller (only makemeta_test.rs:143,287,347); `benc()` at :1036 recomputes the same `tr_sys_path_basename` instead of calling it.
- crates/libtransmission/src/makemeta.rs:244-248 — TEST-ONLY: `is_private()` has no production caller (only makemeta_test.rs:147,225).
- crates/libtransmission/src/makemeta.rs:301-308 — `top()` has no caller in production or tests; dead code.

## COMPLEXITY
- crates/libtransmission/src/makemeta.rs:726 — `blocking_make_checksums`, about 18 branches, nesting depth 5 (while, while, if, if-let, if).
- crates/libtransmission/src/makemeta.rs:952 — `benc`, about 13 branches, nesting depth 3.

## REWRITE?
yes — the checksum worker (70-90 and 726-944) needs a redesign with shared atomic state, a `Result` return, and index-based hashing rather than patching; the remaining methods can be cleaned in place.
