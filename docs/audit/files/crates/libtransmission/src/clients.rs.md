# crates/libtransmission/src/clients.rs
lines: 1312 | unsafe: 3

## BUG?
- crates/libtransmission/src/clients.rs:1164 — the "Mbrst" (burst!) entry is never selected because the earlier "M" entry (line 1163) wins the equal_range lower bound, so burst_formatter is dead; same lookup algorithm as upstream.
- crates/libtransmission/src/clients.rs:1169 — the "QVOD" entry is never selected because the earlier "Q" entry (line 1168) matches first, so qvod_formatter is dead; same lookup as upstream.
- crates/libtransmission/src/clients.rs:1139 — the "-WT-" entry is never selected because the earlier "-WT" entry (line 1138) matches first; the no_version_formatter row is dead.
- crates/libtransmission/src/clients.rs:632,801,1211 — comparisons and conversions go through `c_char`, so signedness differs by target (signed on x86_64, unsigned on aarch64 Linux); mirrors upstream `char` but output is platform-dependent for bytes >= 0x80.
- crates/libtransmission/src/clients.rs:480,484,486 — `&peer_id[6..10]`, `peer_id[4]`, `peer_id[5]` panic on inputs shorter than 10/6 bytes where upstream reads out of bounds (UB); not reachable from tr_clientForId, which always passes 20 bytes.
- crates/libtransmission/src/clients.rs:316,359 — `&r#in[..9]` and `r#in[0]` panic on empty or short input where upstream over-reads (UB-clients-001/002); not reachable from tr_clientForId, which always passes 20 bytes.
- crates/libtransmission/src/clients.rs:89-90 — `buflen().wrapping_sub(1)` with a zero-length remainder would index `self.buf[self.pos]` out of bounds; currently unreachable because buf_append always leaves at least one byte for the NUL.

## UNSAFE
- crates/libtransmission/src/clients.rs:98 — FFI-required | removable-with-refactor (write through a bounded `&mut [u8]` cursor, e.g. std::io::Write on a slice, instead of shim `format_to_n` raw pointer) — raw-pointer write of at most `n` bytes; callers in values.rs:206,518,531,544 depend on `format_into`.
- crates/libtransmission/src/clients.rs:1191 — removable-with-refactor (change `tr_clientForId` to take `&mut [u8]` and update handshake.rs:1295, peer_msgs.rs:4668, tests) — builds a slice from a caller-supplied raw pointer and length.
- crates/libtransmission/src/clients.rs:1288 — removable-trivially (replace `libc::isprint` with `(0x20..=0x7e).contains(&c)`, the C-locale definition) — libc call; differs only if a non-C locale were set.

## RUSTIFY
- crates/libtransmission/src/clients.rs:1186 — `tr_clientForId(buf: *mut c_char, buflen, ..)` is an out-param raw-pointer API; return a `String` (or write into `&mut [u8]`) instead, updating the handshake/peer_msgs/test call sites.
- crates/libtransmission/src/clients.rs:1258 — `formatter: Option<fn(..)>` is always `Some` in the table (lines 1048-1178); store a plain fn pointer and drop the `.unwrap()`.
- crates/libtransmission/src/clients.rs:1253-1256 — hand-rolled `shim::equal_range` with two comparators; a `partition_point` on the prefix comparison, or a `binary_search_by`, expresses the same lookup.
- crates/libtransmission/src/clients.rs:1265-1267 — "nothing matched" is signalled by probing `buf[0] == 0`; decoders returning `Option<&[u8]>` would replace the sentinel.
- crates/libtransmission/src/clients.rs:1280-1304 — manual `while i < 8` index loop with `wrapping_add`; `for &c in &peer_id[..8]` replaces it.
- crates/libtransmission/src/clients.rs:183-210 — 256-entry `[&[u8]; 256]` table of mostly "x" entries; a `match` on the byte (or a const fn) expresses base62str directly.
- crates/libtransmission/src/clients.rs:906 — `#[repr(C)]` on `Client` is unneeded (no FFI use of the struct).
- crates/libtransmission/src/clients.rs:220-223 — `strint(pch, span, base)` takes a separate span that every caller pairs with a slice (`&id[3..]`, span 2); deriving the span from the slice length removes ~25 redundant arguments.

## DRY / YAGNI / KISS
- crates/libtransmission/src/clients.rs:529-533 — amazon_formatter body is identical to the first branch of aria2_formatter at lines 541-542; share one helper.
- crates/libtransmission/src/clients.rs:503-515 — three_digit_formatter and four_digit_formatter are the same code with one extra field; one helper parameterised by digit count suffices.
- crates/libtransmission/src/clients.rs:519-523, 553-554, 714-715 — `buf_append(&mut buf, &B(name))` fallback is repeated; no_version_formatter is the same fallback and could be reused by aria2/mainline.
- crates/libtransmission/src/clients.rs:1222-1234 — the two Compare operators are mirror images with the same prefix-truncation expression; factor the truncation into one helper.
- crates/libtransmission/src/clients.rs:1217-1247 — `struct Compare` is a zero-sized type with `new()` and `Default`; plain closures passed to equal_range remove the type and its impls.
- crates/libtransmission/src/clients.rs:906-907 — `Client` is `Copy` and carries `Debug` though nothing uses either; minimal derives are enough.

## COMPLEXITY
- crates/libtransmission/src/clients.rs:tr_clientForId (1186) — about 9 branches, nesting depth 3 (if-let chain, equal_range guard, while loop with if/else).
- crates/libtransmission/src/clients.rs:decodeShad0wClient (309) — about 14 branches (two while loops, an 8-arm match, several guards).
- crates/libtransmission/src/clients.rs:transmission_formatter (778) — about 4 branches in an if/else-if chain.
- crates/libtransmission/src/clients.rs:mainline_formatter (695) — about 3 branches.
- crates/libtransmission/src/clients.rs:aria2_formatter (537) — about 3 branches with a nested compound condition.
- crates/libtransmission/src/clients.rs:bits_on_wheels_formatter (598) — about 3 branches.
- crates/libtransmission/src/clients.rs:decodeBitCometClient (440) — about 5 branches (lead-match chain plus bitlord ternary).

## REWRITE?
no — the file is a faithful, self-contained port of a formatter table; fix the raw-pointer output API and the `Option`/`Compare` scaffolding in place rather than rewriting the module.
