# crates/libtransmission/src/torrents.rs
lines: 478 | unsafe: 5

## BUG?
- crates/libtransmission/src/torrents.rs:332,342,352 — `operator_call__2/3/4` are safe `pub fn`s that dereference caller-supplied `*const tr_torrent`; a null or dangling pointer passed from safe code is undefined behaviour.
- crates/libtransmission/src/torrents.rs:431-435 — `remove` only checks `tor` for null via `TR_ASSERT!`, which is a no-op in release, before dereferencing it with `(*tor).id()`; null reaches UB in release builds (upstream dereferences equally).
- crates/libtransmission/src/torrents.rs:440-443 — `remove` drops every `by_hash_` entry whose info hash equals `tor`'s, not only the pointer `tor`; two live torrents sharing an info hash are both removed from the hash index (matches upstream erase(begin,end)).
- crates/libtransmission/src/torrents.rs:416 — `self.by_id_.len() as tr_torrent_id_t` truncates `usize` to `i32`, so ids wrap after `i32::MAX` additions (upstream static_cast has the same truncation).

## UNSAFE
- crates/libtransmission/src/torrents.rs:335,345,355 — removable-with-refactor (make the comparator take `&tr_sha1_digest_t` or `&tr_torrent` instead of `*const tr_torrent`) — the raw-pointer deref lives in a safe fn only because the comparator takes pointers.
- crates/libtransmission/src/torrents.rs:398 — removable-with-refactor (hold `&tr_torrent` references or a session-owned handle in `by_hash_`/`by_id_` instead of `*mut tr_torrent`) — the deref is needed only because the collections store raw pointers.
- crates/libtransmission/src/torrents.rs:435 — removable-with-refactor (same storage change as :398, or pass `&tr_torrent` to `remove`) — the deref reads `id()` from a raw pointer that the signature could carry as a reference.

## RUSTIFY
- crates/libtransmission/src/torrents.rs:63-67 — `get` returns `*mut tr_torrent` with `null_mut` as the "absent" sentinel; `Option<...>` expresses this.
- crates/libtransmission/src/torrents.rs:369-373, 380-384, 391-407 — `get__4`, `get__2`, `find_from_obfuscated_hash` return raw pointers with null sentinels; `Option` is the idiomatic form.
- crates/libtransmission/src/torrents.rs:181 — `get_matching` takes `Box<dyn FnMut(*const tr_torrent) -> bool>`, a heap-allocated closure mirroring `std::function`; a generic `impl FnMut` parameter avoids the box.
- crates/libtransmission/src/torrents.rs:111-156 — `cbegin`/`begin`/`cend`/`end` return `usize` indices (`0` and `len()`) as stand-ins for C++ iterators; `iter()` is the native form and already exists at :257.
- crates/libtransmission/src/torrents.rs:459-461 — manual `for &(id, removed_at) in ...` plus `if` push loop; `filter`/`map`/`collect` express this directly.
- crates/libtransmission/src/torrents.rs:472-474 — `sort_unstable_by(|a, b| a.cmp(b))` then `dedup`; `sort_unstable()` is the native form.
- crates/libtransmission/src/torrents.rs:318-361 — comparator emulated with an anonymous-struct type, a `const` instance, and four `operator_call__N` overloads; a free function or `Ord` impl is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrents.rs:261-283 — the `tr_torrents__Key` trait with four impls exists only to emulate C++ `contains` overloads; two plain methods (`contains_id`, `contains_hash`) are simpler.
- crates/libtransmission/src/torrents.rs:318-361 and :383-384, :420, :441 — the info-hash comparison is repeated across four comparator overloads and four call sites; one `fn` comparing `&tr_sha1_digest_t` values covers all cases.
- crates/libtransmission/src/torrents.rs:111-123, 124-131, 133-158 — `begin`/`begin__2`, `cbegin` and `end`/`end__2` are duplicated const/mut pairs that return the same value; one accessor each is enough.
- crates/libtransmission/src/torrents.rs:241-249 — `let mut this = Self {...}; this` binding pattern.
- crates/libtransmission/src/torrents.rs:195-196 — `self.by_id_[0..self.by_id_.len()]` is just `&self.by_id_[..]`.
- crates/libtransmission/src/torrents.rs:203-207 — `get_all` boxes a closure that always returns `true`; with a generic predicate it becomes `get_matching(|_| true)`.
- crates/libtransmission/src/torrents.rs:97-103 and :199-209 — `contains<T>` and `get_all` use transcription-style `__N` method names (`get__2/3/4`) that obscure the overload intent.

## COMPLEXITY
- none (largest function `get_matching` :181 has one closure and one filter; no function exceeds a few branches).

## REWRITE?
no — the sorted-vector-plus-id-table design matches the C++ and is sound; the fixes are raw-pointer to reference/Option changes and comparator consolidation.
