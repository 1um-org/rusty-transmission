# crates/libtransmission/src/announce_list.rs
lines: 930 | unsafe: 5

## BUG?
- crates/libtransmission/src/announce_list.rs:338 — `pub fn set` is a safe fn that dereferences `announce_urls.add(i)` and `tiers.add(i)` and runs `cstr_to_sv` on each pointer with no null or length check, so safe callers can cause UB; it must be `unsafe fn` or take slices.
- crates/libtransmission/src/announce_list.rs:347 — the `bool` returned by `add__2` is discarded, so invalid URLs are silently dropped (upstream C++ 345 also ignores `add()`'s result).
- crates/libtransmission/src/announce_list.rs:575 — `wrapping_add(1)` makes the tier after the type's maximum wrap to 0, colliding with tier 0 and breaking tier ordering; C++ `back().tier + 1` truncates the same way, and the increment at 519 wraps identically.
- crates/libtransmission/src/announce_list.rs:586 — `fetch_add` on an `AtomicU32` wraps after 2^32 ids, so duplicate tracker ids become possible (C++ `id++` also wraps).
- crates/libtransmission/src/announce_list.rs:655 — `.unwrap()` on the re-parsed candidate (repeated at 697-700) panics if `tr_urlParse` returns None instead of treating the sibling as non-matching; this is the realized form of upstream-bug UB-announce_list-002/-003.
- crates/libtransmission/src/announce_list.rs:817 — `save()` returns false when the parse-back check fails without populating `error`, so the caller gets no diagnostic (C++ 817-818 is identical).

## UNSAFE
- crates/libtransmission/src/announce_list.rs:347 — removable-with-refactor (decode the C arrays at the FFI boundary and pass slices) — raw `add` and deref plus `cstr_to_sv` over caller-supplied arrays.
- crates/libtransmission/src/announce_list.rs:644,655,684,697 — removable-with-refactor (store `tr_url_parsed_t` fields as offsets or `&str` instead of raw pointers) — each derefs a raw view into parsed URL storage that the SAFETY comments must keep alive.

## RUSTIFY
- crates/libtransmission/src/announce_list.rs:60 — `compare` returning i32, plus `operator_lt` (86) and `operator_eq` (96), hand-roll `Ord`/`PartialOrd`/`PartialEq`; use the traits.
- crates/libtransmission/src/announce_list.rs:134 — `begin()`/`end()` return usize indices rather than iterators; callers should use `iter()` (already at 290).
- crates/libtransmission/src/announce_list.rs:187 — `operator_eq` and `operator_ne` (197) are methods; `#[derive(PartialEq)]` on `tr_announce_list` gives `==` and `!=`.
- crates/libtransmission/src/announce_list.rs:210 — overload-mirroring names `add__2`, `add__3`, `remove__2`, `new__3` and `find__2` copy C++ overloads; give each a distinct name.
- crates/libtransmission/src/announce_list.rs:344 — manual `while i < n` with `i.wrapping_add(1)`; use a `for` loop over the zipped slices.
- crates/libtransmission/src/announce_list.rs:547 — `unwrap_or(usize::MAX)` sentinel followed by `pos != usize::MAX`; use `if let Some(pos)`.
- crates/libtransmission/src/announce_list.rs:596 — `find`/`find__2` return usize with `len()` as the not-found sentinel (also 365, 387, 417); return `Option<usize>`.
- crates/libtransmission/src/announce_list.rs:729 — manual loop with `mem::take` over `tiers_map`; `tiers_map.into_values().map(tr_variant::new__2).collect()` does the same.
- crates/libtransmission/src/announce_list.rs:852 — `&line[0..min(len.wrapping_sub(1), len)]`; `line.strip_suffix(b"\r")` is the idiomatic form.
- crates/libtransmission/src/announce_list.rs:889 — `*self = scratch.clone();` copies a list that is dropped right after; `*self = scratch;` suffices.

## DRY / YAGNI / KISS
- crates/libtransmission/src/announce_list.rs:379 — `remove__2(id)` duplicates `remove(&str)` (357-377) apart from the finder; share one `remove_at(index)`.
- crates/libtransmission/src/announce_list.rs:613 — `find` duplicates `find__2` (596); both take `&mut self` but only read, so they should take `&self`.
- crates/libtransmission/src/announce_list.rs:405 — the URL-validation prelude (405-411) is repeated at 438-444 in `add__2`; factor it out.
- crates/libtransmission/src/announce_list.rs:670 — `can_add`'s `is_same` and `get_tier`'s `is_sibling` (634) repeat the same fast-path `tr_strv_contains` plus `tr_urlParse` prelude; one helper can serve both.
- crates/libtransmission/src/announce_list.rs:276 — `#[repr(C)]` on `tr_announce_list` (and 103 on `tr_announce_list__tracker_info`) with no FFI use visible here; the struct holds a `Vec`, which has no C layout.

## COMPLEXITY
- crates/libtransmission/src/announce_list.rs:835 — `parse`, ~7 branches (while, ends_with, empty, tier-size, else-if, else), nesting depth 4.
- crates/libtransmission/src/announce_list.rs:779 — `save`, ~5 branches (four ifs plus an `if let`), nesting depth 3.

## REWRITE?
no — the translation is faithful and mostly sound; the `set` soundness issue, the sentinel-returning APIs and the trait cleanups are local fixes.
