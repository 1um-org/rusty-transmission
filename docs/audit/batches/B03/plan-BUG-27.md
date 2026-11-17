# BUG-27 magnet metadata: fix plan (read-only analysis, port branch)
Sources: docs/audit/PLAN-units-bugs.md (BUG-27), docs/audit/review/metainfo.md rows A07-B2, A07-B8; ledger UB-magnet_metainfo-001 (ledger-bugs.md:50). Paths below are under crates/libtransmission/src/.
Sub-items in "What": 3 (upper bound; btmh info_hash2_str_; base32 .get()). Plus A07-B2 is "high".

## 1. is_valid_metadata_size upper bound (A07-B2)
- Now: torrent_magnet.rs:59-61
  `pub fn is_valid_metadata_size(size: i64) -> bool {` / `return size > 0;`
- Change: add `const MaxMetadataSize: i64 = 64 * 1024 * 1024;` near torrent_magnet.rs:50, return `size > 0 && size <= MaxMetadataSize`. Callers unchanged: torrent_magnet.rs:277 (TR_ASSERT), :310 (maybe_start_metadata_transfer, returns early), peer_msgs.rs:2973 (sets ut_metadata_id_=0).
- Regression test A (unit): in torrent_magnet_test.rs or a #[cfg(test)] block in torrent_magnet.rs: input `1i64 << 40` -> assert `!is_valid_metadata_size(1<<40)`. Fails today (returns true).
- Regression test B (peer): crates/libtransmission/src/tests/peer_msgs_test.rs (no LTEP metadata_size test exists today): feed an LTEP handshake with `metadata_size` = 1<<40 and a magnet torrent without metainfo; assert `tor.metadata_download_` stays None / metadata_ not resized (assert no transfer started). Fails today: maybe_start_metadata_transfer resizes metadata_ to 2^40 bytes.
- Note: the 64 MiB cap is an extrapolation; real info dicts are far below it.

## 2. Set info_hash2_str_ for btmh (A07-B8)
- Now: magnet_metainfo.rs:623 `self.info_hash2_ = hash.unwrap();` (inside the urn:btmh:1220 branch, ~:618-624). info_hash2_str_ is never assigned in parseMagnet (only declared :155, default :160). Reader: info_hash2_string() at :117-119.
- Change: after the xt loop, before `self.info_hash_str_ = tr_sha1_to_string(...)` (magnet_metainfo.rs ~:640), add
  `if self.info_hash2_ != [0; 32] { self.info_hash2_str_ = tr_sha256_to_string(&self.info_hash2_); }`
  (same pattern as torrent_metainfo.rs:1469 per the review).
- Test: magnet_metainfo_test.rs, extend `magnetParse` (TEST_F at :33) or new TEST_F `MagnetMetainfoTest.hybridInfoHash2String`: parse `magnet:?xt=urn:btih:<40hex>&xt=urn:btmh:1220<64hex>`; assert `info_hash2_string() == tr_sha256_to_string(info_hash2())`. Fails today (string empty).

## 3. Base32 lookup with .get() (UB-magnet_metainfo-001)
- Now: magnet_metainfo.rs:286 `let digit: i32 = Base32Lookup[lookup as usize];` (Base32Lookup is [i32;80] at :241). Preceded by lookup<0 skip at :278-283. Upper bound is not checked, so byte values giving lookup >= 80 panic (safe bounds panic inside an unsafe fn). On aarch64 (`in` is char, zero-extended per the comment at :276) a high byte such as 0xC0 gives lookup 144 -> panic.
- Change: `let digit: i32 = match Base32Lookup.get(lookup as usize) { Some(&d) => d, None => 0xFF };` then the existing `if digit == 0xFF { break 'cont; }` at :287 skips it. Or `.get(..).copied().unwrap_or(0xFF)`.
- Test: inline #[cfg(test)] in magnet_metainfo.rs (module starts :652; existing base32_to_sha1_skips_bytes_with_high_bit_on_signed_char at :670). Add `base32_to_sha1_skips_out_of_table_bytes`: input 20-byte-valid-base32 string with one byte 0xC0 (as u8 as c_char) inserted; expect no panic and output equal to the output without it. Fails today on a target where the byte is zero-extended (panic); on x86_64 it is skipped by the <0 branch so may PASS there (doubt).
- Doubt: parseMagnet already pre-validates base32 chars (magnet_metainfo.rs:373-375), so this is probably unreachable from the magnet path; it matters only for direct callers of the unsafe fn.

## Already fixed / wrong in unit
- Nothing in BUG-27 appears already fixed on port. The UB-magnet_metainfo-002 (info_hash2_ keys) is a separate "not-a-bug" per metainfo.md:8, not part of this unit.
- Unit line refs are accurate except "magnet_metainfo.rs:272-286" is correct; "torrent_magnet.rs:236" is div_ceil, not pieces_needed_ (the pieces_needed_ size use is at :236 indirectly only) - the actual sizing sink for the DoS is :288 metadata_.resize and :290 create_all_needed(n).

## COORD rulings (binding)
- 64 MiB cap is in the unit text itself (named const). Base32 test: call the lookup function directly with bytes 0x80..=0xFF (cast as the function expects); the dev container is Linux on the host arch, where c_char may be unsigned, so it should panic before the fix. If the before-run does not fail, say so in the report; do not invent a failing test.
