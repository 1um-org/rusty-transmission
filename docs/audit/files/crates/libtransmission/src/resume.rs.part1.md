# crates/libtransmission/src/resume.rs lines 1-1016
lines: 1016 | unsafe: 35

## BUG?
- crates/libtransmission/src/resume.rs:807 — `imin.unwrap() as u16` silently wraps out-of-range idle minutes from the resume file (-1 becomes 65535, 65536 becomes 0); upstream resume.cc:404 narrows the same way, so this matches C++ but has no range check.
- crates/libtransmission/src/resume.rs:780 — `i.unwrap() as u8` wraps the saved ratio mode with no validation (257 becomes 1, -1 becomes 255) before building `tr_ratiolimit`.
- crates/libtransmission/src/resume.rs:816 — `i as u8` wraps the saved idle mode the same way before building `tr_idlelimit`.
- crates/libtransmission/src/resume.rs:606 — `priority.unwrap() as i8` truncates a saved file priority with no range check, so an out-of-range value (256) wraps to a valid-looking priority (0); matches upstream static_cast.
- crates/libtransmission/src/resume.rs:716 — `tr_torrentUseSessionLimits(tor, ...)` passes the raw torrent pointer from a safe fn with no `unsafe` block or SAFETY comment, unlike every neighbouring torrent access.
- crates/libtransmission/src/resume.rs:291-297 — safe `add_peers` takes `*mut tr_torrent` and passes `l.as_ptr()` and `pex.as_ptr()` to `tr_pex::from_variant` and `tr_peerMgrAddPex` with no `unsafe` block, so any safe caller can hand it an invalid pointer.
- crates/libtransmission/src/resume.rs:934,1002 — `subpaths` holds `*const [u8]` pointers into the torrent's own file-subpath storage, which is then read at 997-999 after `set_file_subpath` (1002) may have mutated that storage; pointers for later indices can dangle if it reallocates.
- crates/libtransmission/src/resume.rs:357,882 — `tr_variant::unmanaged_string` borrows label and subpath strings from `tor` into `list`, which is then stored in the map; the map must not outlive the torrent's label or path storage (upstream has the same borrow).
- crates/libtransmission/src/resume.rs:966-988 — the duplicate-filename check rejects the whole saved list when two metainfo-only subpaths (from 934, for files with no entry) collide, yet the comment at 957-959 says a torrent's own list can't name a file twice; the code does not check where the duplicate came from.

## UNSAFE
- crates/libtransmission/src/resume.rs:273,283 — removable-with-refactor (make `tr_pex::to_variant` take `&[tr_pex]` instead of pointer plus length) — the pointer and length come straight from a live `Vec`.
- crates/libtransmission/src/resume.rs:316,331,465 — removable-with-refactor (pass `&mut tr_torrent` into `load_peers`/`load_dnd` instead of `*mut`) — raw deref exists only to feed the logging macros.
- crates/libtransmission/src/resume.rs:397,421,473,478,507,520,523,573,578,595,606,691,699,708,771,780,807,816,860,905,910,939 — removable-with-refactor (change the `tor: *mut tr_torrent` parameters of the `load_*` fns to `&mut tr_torrent`) — each block is a plain `(*tor)` access with no aliasing need.
- crates/libtransmission/src/resume.rs:934,964,970,980,983,997,999,1002 — removable-with-refactor (keep borrowed `&[u8]` slices with a lifetime instead of `*const [u8]`) — raw slice pointers are used only to sidestep borrowck, and 1002 mutates `tor` while they are live.

## RUSTIFY
- crates/libtransmission/src/resume.rs:181-198 — C++ `enum class FileListAlignment : uint8_t` is emulated as a `#[repr(transparent)]` newtype plus three separate `impl` consts; a real `#[repr(u8)] enum` gives exhaustive matches.
- crates/libtransmission/src/resume.rs:266,291,303,367,415,457,560,685,724,755,791,837,892 — C++-style `tor: *mut tr_torrent` parameters on safe functions; take `&mut tr_torrent` so the unsafe blocks in each body can go.
- crates/libtransmission/src/resume.rs:222-231,548-552,589-610,880-884,927-953,990-1006 — manual `while i < n { ...; i = i.wrapping_add(1) }` index loops with separate `pos` counters; `enumerate()` or `filter`/`zip` over the file list expresses the same logic.
- crates/libtransmission/src/resume.rs:349-361,439-451,869-886 — `Vec::new()`, `reserve`, then a push loop; `collect()` over the iterator is the idiomatic form.
- crates/libtransmission/src/resume.rs:924 — `Vec<*const [u8]>` raw pointers where `Vec<&[u8]>` with a lifetime would express the same thing.
- crates/libtransmission/src/resume.rs:780,816,807 — integer-as-enum conversion via `as` (`tr_ratiolimit(x as u8)`, `tr_idlelimit(x as u8)`); a `TryFrom<i64>` with an error path would replace the silent wrap.
- crates/libtransmission/src/resume.rs:176 — `const MaxRememberedPeers: u32 = 200;` is then cast with `as usize` at 293, 269 and 279; typing the constant as `usize` removes three casts.

## DRY / YAGNI / KISS
- crates/libtransmission/src/resume.rs:269-285 — `save_peers` repeats the same block for IPv4 and IPv6, differing only by address family and key; one helper `save_pex(map, tor, af, key)` covers both.
- crates/libtransmission/src/resume.rs:309-335 — `load_peers` repeats the same block for IPv4 and IPv6, differing only by log text and key.
- crates/libtransmission/src/resume.rs:437-451,543-554,869-886 — `save_dnd`, `save_file_priorities` and `save_filenames` are the same per-file list builder with different accessors; one generic helper suffices.
- crates/libtransmission/src/resume.rs:471-486,571-586,903-918 — the alignment and `Unusable` prelude is copied verbatim into `load_dnd`, `load_file_priorities` and `load_filenames`.
- crates/libtransmission/src/resume.rs:652-679 — `save_ratio_limits` and `save_idle_limits` have the same shape; `load_ratio_limits` (755-787) and `load_idle_limits` (791-823) likewise.
- crates/libtransmission/src/resume.rs:532-536,645-649,664-668 — three identical `impl tr_variant__Val` blocks, each `operator_assign(self.0 as i64)`; a single generic impl or macro covers them.
- crates/libtransmission/src/resume.rs:184-198 — the commented-out C++ enum is followed by an active three-impl definition; the old text adds noise without carrying meaning.

## COMPLEXITY
- crates/libtransmission/src/resume.rs:load_filenames (892-1011) — about 10 branches, nesting depth 4 (while, if has-entry, if non-empty sv, if duplicate), and two separate passes over the file list.
- crates/libtransmission/src/resume.rs:load_dnd (457-527) — about 7 branches, nesting depth 3, with a ternary-style push and an inline `pos` side effect.
- crates/libtransmission/src/resume.rs:load_file_priorities (560-614) — about 5 branches, labeled-block `continue` emulation (591-597), nesting depth 3.
- crates/libtransmission/src/resume.rs:file_list_alignment (202-246) — about 4 branches plus a full file scan; short, but the scan runs on every load that is not an exact match.

## REWRITE?
no — the chunk mirrors upstream resume.cc closely and the logic is sound. The issues are local: switch the `*mut tr_torrent` parameters to references, factor the per-file list helpers, and add range checks on the narrowing casts.
