# crates/libtransmission/src/magnet_metainfo.rs
lines: 688 | unsafe: 7

## BUG?
- crates/libtransmission/src/magnet_metainfo.rs:286 — `Base32Lookup[lookup as usize]` has no bounds check against 80; on aarch64 (unsigned `c_char`) a byte >= 0x80 gives lookup >= 80 and Rust panics where C++ is UB (upstream-bug UB-magnet_metainfo-001), though `parseBase32Hash` pre-filters such bytes so production is unreachable.
- crates/libtransmission/src/magnet_metainfo.rs:622,634 — `parseMagnet` sets `info_hash2_` for a `btmh` xt but never computes `info_hash2_str_` (only `info_hash_str_` at 634), so `info_hash2_string()` stays empty; this mirrors upstream `magnet-metainfo.cc` which also never sets `info_hash2_str_` (upstream-bug UB-magnet_metainfo-002).
- crates/libtransmission/src/magnet_metainfo.rs:147 — `#[repr(C)]` on a struct whose fields are `Vec`s gives no C-ABI layout guarantee, so the claimed C++ layout compatibility does not hold; no FFI consumer of this struct is visible in this file.

## UNSAFE
- crates/libtransmission/src/magnet_metainfo.rs:257 — removable-with-refactor (slice-based `fn base32_to_sha1(out: &mut [u8; 20], input: &[u8])`, which also makes the `libc::memset` at 262 a trivial `fill(0)`) — `pub unsafe fn` over raw out/in pointers; body derefs/offsets at 272,306,323,334,347; no `extern "C"` export, so not FFI-required.
- crates/libtransmission/src/magnet_metainfo.rs:385 — removable-with-refactor (safe call once `base32_to_sha1` takes slices) — unsafe block passing `digest.as_mut_ptr()` and `sv.as_ptr()`.
- crates/libtransmission/src/magnet_metainfo.rs:457,468,479 — removable-with-refactor (`tr_urlPercentEncode` taking `&mut Vec<u8>` instead of `shim::back_inserter` over raw writes) — unsafe blocks justified only by the back-insert shim.
- crates/libtransmission/src/magnet_metainfo.rs:548 — removable-with-refactor (`tr_urlParse` returning borrowed slices instead of a raw `*const` scheme) — dereferences a raw `scheme` pointer into `magnet_link`, lifetime enforced only by convention.
- crates/libtransmission/src/magnet_metainfo.rs:661 — removable-with-refactor (same slice-based `base32_to_sha1` signature) — unsafe call in the test helper `decode`; the test itself stays.

## RUSTIFY
- crates/libtransmission/src/magnet_metainfo.rs:257 — raw `*mut u8`/`*const c_char` out/in parameters should be `&mut [u8; 20]` and `&[u8]`, with the digest returned instead of written through an out-param.
- crates/libtransmission/src/magnet_metainfo.rs:270 — manual `while` index loop with labelled `'lp`/`'cont` blocks emulating `break`/`continue` should be a `for &c in input` loop.
- crates/libtransmission/src/magnet_metainfo.rs:241 — `[i32; 80]` table with `0xFF` sentinel should be `[Option<u8>; 80]` (or `[u8; 80]` plus `Option` at the lookup).
- crates/libtransmission/src/magnet_metainfo.rs:288 — `if digit == 0xFF { continue }` sentinel check should be a `let Some(digit) = ... else { continue }`.
- crates/libtransmission/src/magnet_metainfo.rs:375 — manual `all()` with hand-computed range check and `as i32` casts should use `sv.iter().all(|&c| BASE32_LOOKUP.get(...).is_some_and(...))`.
- crates/libtransmission/src/magnet_metainfo.rs:516 — `position(...).unwrap_or(len)` then compare to `len` should be `if urls.iter().any(|e| e == webseed) { return; }`.
- crates/libtransmission/src/magnet_metainfo.rs:539 — `hash.as_ref().unwrap()` after `is_some()` should be an `if let Some(hash)` binding.
- crates/libtransmission/src/magnet_metainfo.rs:544 — `!parsed.is_some() || ...` plus three `parsed.as_ref().unwrap()` calls should be a single `let Some(parsed) = tr_urlParse(..) else { ... }`.
- crates/libtransmission/src/magnet_metainfo.rs:548 — raw-pointer deref of `scheme` should be a safe borrowed comparison once `tr_urlParse` returns borrowed data.
- crates/libtransmission/src/magnet_metainfo.rs:595 — nested `else if` chain with hand-sliced prefixes at 603 and 620 should be a `match` on `strip_prefix` results.
- crates/libtransmission/src/magnet_metainfo.rs:605,623 — `hash.unwrap()` after `is_some()` should use the bound value from `if let`.
- crates/libtransmission/src/magnet_metainfo.rs:445 — `magnet()` uses transpiled `buf.operator_add_assign(&sv!(..))` and the unsafe back-insert shim where `push_str`/`extend_from_slice` on a `Vec<u8>` suffices.
- crates/libtransmission/src/magnet_metainfo.rs:97 — `announce_list__2` and similar `__2` suffixes are transpiler artifacts that should be idiomatic names (e.g. a `const` accessor) without the suffix.

## DRY / YAGNI / KISS
- crates/libtransmission/src/magnet_metainfo.rs:401,408 — `parseHash` repeats the `{ let hash = ...; if hash.is_some() { return hash } }` block twice; `tr_sha1_from_string(sv).or_else(|| parseBase32Hash(sv))` is one expression.
- crates/libtransmission/src/magnet_metainfo.rs:421 — `parseHash2` is a one-line wrapper over `tr_sha256_from_string` with a single caller (618); inline it.
- crates/libtransmission/src/magnet_metainfo.rs:452,461,472 — the `&dn=`, `&tr=`, `&ws=` blocks in `magnet()` repeat the same push-literal-then-percent-encode shape; a single helper or loop removes the triplication.
- crates/libtransmission/src/magnet_metainfo.rs:2,227 — `use std::ffi::{c_char, c_void};` is imported twice (top level and inside `mod bitzi`).
- TEST-ONLY: none found; `base32_to_sha1` has a production caller at 385, and `decode` at 657 is a test helper inside the test module.

## COMPLEXITY
- crates/libtransmission/src/magnet_metainfo.rs:531 `parseMagnet` — about 16 branches (if/else-if chains, `||`, `&&`, loop), nesting depth 5.
- crates/libtransmission/src/magnet_metainfo.rs:257 `base32_to_sha1` — about 9 branches (while, `continue` guards, index/offset checks), nesting depth 5.

## REWRITE?
yes — the body is transliteration scaffolding (raw pointers, labelled loops, `__2` shims, repeated `as_ref().unwrap()`, unsafe back-insert writes); a slice-based safe `base32_to_sha1` and a `magnet()` built on `Vec<u8>` pushes would remove most of the unsafe and the complexity, with the test module at 651-688 pinning the decode behaviour.
