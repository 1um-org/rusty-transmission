# crates/libtransmission/src/blocklist.rs
lines: 1417 | unsafe: 11

## BUG?
- crates/libtransmission/src/blocklist.rs:1002,1067 — `file_info.size as usize` truncates a u64 on 32-bit targets; compare and subtract in u64 instead.
- crates/libtransmission/src/blocklist.rs:1038,1206 — `len().wrapping_sub(BinFileSuffix.len())` then slicing panics (not UB) for a path shorter than 4 bytes; `strip_suffix` avoids it.
- crates/libtransmission/src/blocklist.rs:764 — `read_until(...).unwrap_or(0)` turns an I/O error into EOF, silently truncating the loaded blocklist (upstream getline is equally silent, so this is a lost error, not a divergence).
- crates/libtransmission/src/blocklist.rs:1021 — `let _ = r#in.read_exact(&mut tmp)` discards the error, so a failed prefix read is reported as an unsupported format and triggers a rebuild with no log.
- crates/libtransmission/src/blocklist.rs:1074 — any `read_exact` error ends the record loop, not only EOF, so a real I/O error silently drops the remaining rules.
- crates/libtransmission/src/blocklist.rs:928,1122 — `ensureLoaded` uses `rules_.is_empty()` as its loaded flag, so a zero-entry or unsupported .bin is re-read and re-logged on every `contains()` call.
- crates/libtransmission/src/blocklist.rs:1208 — the previous source file is removed before the copy at 1212 is attempted, so a failed copy loses the old blocklist source.
- crates/libtransmission/src/blocklist.rs:1367 — `update_primary_blocklist` builds its path from `folder_`, which is empty until `load()` runs, so it would write `/<DEFAULT>.bin` at filesystem root (same as upstream's empty std::string, but the Rust API is public).

## UNSAFE
- crates/libtransmission/src/blocklist.rs:360,364 — removable-with-refactor (add a safe byte-encoding accessor on `tr_address` in net.rs and call it here) — both union reads are already guarded by `is_ipv4()`/`is_ipv6()`, so the unsafe only re-reads the discriminant.
- crates/libtransmission/src/blocklist.rs:390,426,745,987 — FFI-required — `tr_strerror` is a C-ABI call; the four identical SAFETY-annotated sites should share one wrapper.
- crates/libtransmission/src/blocklist.rs:406 — removable-with-refactor (change `save` to take `&[address_range_t]`; its callers at 1052, 1246 and 1331 already hold slices) — removes the raw-pointer slice construction.
- crates/libtransmission/src/blocklist.rs:676 — removable-trivially (`u32::from_be`) — `libc::ntohl` is a pure byte-order conversion.
- crates/libtransmission/src/blocklist.rs:679,684 — removable-trivially (`u32::to_be`) — `libc::htonl` is a pure byte-order conversion.
- crates/libtransmission/src/blocklist.rs:1072 — removable-with-refactor (read each 40-byte record into `[u8; 40]` and decode with a safe `decode_address_range` mirroring `encode_address`, dropping `AddressRangeMirror`) — writes raw bytes directly into a `tr_address` through a pointer cast.

## RUSTIFY
- crates/libtransmission/src/blocklist.rs:371 — `save` is a safe fn taking a C-style `*const` plus length and dereferencing it at 406; take `&[address_range_t]`.
- crates/libtransmission/src/blocklist.rs:681,686 — raw `*mut u8` is passed from safe code to `tr_address::from_compact_ipv4`; pass a byte slice if the net.rs helper accepts one.
- crates/libtransmission/src/blocklist.rs:472,485,552,585,627 — `usize::MAX` is used as a not-found sentinel; `position`/`find` returning `Option` with `?` is the idiomatic form.
- crates/libtransmission/src/blocklist.rs:499-512,521-534,567-580,597-610,639-652 — `is_some()` then `unwrap()` then `else { return None }` repeated five times; use `let Some(addr) = ... else { return None };`.
- crates/libtransmission/src/blocklist.rs:655-663 — `is_none()` check then `unwrap()` on `tr_num_parse`; use `?` on the Option.
- crates/libtransmission/src/blocklist.rs:697-712 — the loop with early return is `find_map`: `[parsePeerGuardianLine, parseEmuleLine, parseCidrLine].into_iter().find_map(|p| p(line))`.
- crates/libtransmission/src/blocklist.rs:760-769 — `while { clear; read_until; pop } {}` is a manual line reader; `for line in reader.split(b'\n')` strips the separator and surfaces each error (also fixes 764).
- crates/libtransmission/src/blocklist.rs:775-778 — `is_some() && as_ref().unwrap()` is evaluated twice; bind once with `if let Some(range) = ...`.
- crates/libtransmission/src/blocklist.rs:823-831 — three-branch comparator; `sort_unstable_by_key(|r| r.0)` if `tr_address` is `Ord`.
- crates/libtransmission/src/blocklist.rs:838-856 — manual index loop with in-place writes; collecting merged ranges into a new Vec is clearer.
- crates/libtransmission/src/blocklist.rs:866-886 — debug check is a `for` plus a `while` with `wrapping_add`; `ranges.windows(2).all(|w| w[0].1 < w[1].0)`.
- crates/libtransmission/src/blocklist.rs:1124-1174,1179 — C++ `struct Compare` with `operator_call` shims; plain `fn` helpers would do, and `partition_point` is already used.
- crates/libtransmission/src/blocklist.rs:192 — `binFile()` returns `&Vec<u8>`; return `&[u8]` and drop `.as_slice()` at 1392.
- crates/libtransmission/src/blocklist.rs:1392-1404 — `position` followed by `is_some()`/`unwrap()`; use `if let Some(i)`.
- crates/libtransmission/src/blocklist.rs:961-966,1197-1201,1239-1243,1374-1379 — `is_none()` early return then `unwrap()`; use let-else.
- crates/libtransmission/src/blocklist.rs:1341-1355 — loop with push into a Vec; `filter`/`map`/`collect`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/blocklist.rs:54-55,131-132,147-149 — constructor bodies use `let mut this = ...; this`; return the struct expression directly.
- crates/libtransmission/src/blocklist.rs:385-393,421-429,740-748,949-956,982-990,1227-1234 — six near-identical "Couldn't read/save" warning blocks each re-derive `tr_strerror(errno)`; one helper.
- crates/libtransmission/src/blocklist.rs:441-451,1091-1101 — the "Blocklist '{path}' has {count} entry" info log is duplicated; one helper.
- crates/libtransmission/src/blocklist.rs:496-534,564-580,594-610,639-652 — the same parse-address-or-return-None block is repeated four times; one `parse_addr` helper.
- crates/libtransmission/src/blocklist.rs:472,485,627 vs 552,585 — two different search styles for byte search; one `find_bytes` helper.
- crates/libtransmission/src/blocklist.rs:1302,1344 — `getFilenamesInDir(folder)` scans the directory twice per load; collect once.
- crates/libtransmission/src/blocklist.rs:900-904,911 — prefix is built by hand and spliced in via `splice(...).for_each(drop)`; `[prefix, file].concat()` is simpler.
- crates/libtransmission/src/blocklist.rs:340-345,1009,1065,1067 — `AddressRangeMirror` exists only to size the byte view; it is removed by the refactor at 1072.
- crates/libtransmission/src/blocklist.rs:212-213,233-234 — `#[repr(C)]` on `Blocklists__Blocklist` and `Blocklists`; no C consumer is visible in this file, so drop unless a C shim reads these layouts.

## COMPLEXITY
- crates/libtransmission/src/blocklist.rs:720 (parseFile) — ~11 branches (while, if/else chains, swap, sort closure, merge loop, cfg(debug) loops), depth 3.
- crates/libtransmission/src/blocklist.rs:925 (ensureLoaded) — ~13 branches, depth 4 (error, file_info, size checks, rebuild path).
- crates/libtransmission/src/blocklist.rs:545 (parseEmuleLine) — ~8 branches, depth 3.
- crates/libtransmission/src/blocklist.rs:622 (parseCidrLine) — ~7 branches, depth 3.
- crates/libtransmission/src/blocklist.rs:371 (save) — ~7 branches, depth 3.
- crates/libtransmission/src/blocklist.rs:1298 (load_folder) — ~7 branches, depth 3, two directory scans.
- crates/libtransmission/src/blocklist.rs:469 (parsePeerGuardianLine) — ~6 branches, depth 3.

## REWRITE?
no — the logic tracks the C++ closely and its divergences are deliberate; the problems are local (error-logging helper, slice-based save, Option-based parsers, removing the byte-view at 1072 and the pure libc byte-order calls).
