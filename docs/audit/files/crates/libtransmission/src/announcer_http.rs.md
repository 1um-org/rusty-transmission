# crates/libtransmission/src/announcer_http.rs
lines: 1420 | unsafe: 11

## BUG?
- crates/libtransmission/src/announcer_http.rs:744 — `value as u16` silently truncates an out-of-range bencoded peer port with no range check (same wrap as the C++ `static_cast<uint16_t>` at upstream line 743, but worth a guard).
- crates/libtransmission/src/announcer_http.rs:1049-1056,1084-1092 — `request.info_hash[i]` and `response.rows[i]` are indexed for `i < info_hash_count` with no check against `TrMultiscrapeMax` (60, announcer_common.rs:352); a count above 60 panics here where the C++ overflows.
- crates/libtransmission/src/announcer_http.rs:594-606 — the IPv4 `FetchOptions` is copied field by field and forces `on_data_received: None`; any field added to `FetchOptions` later is silently dropped on this path.

## UNSAFE
- crates/libtransmission/src/announcer_http.rs:351,1037 — removable-with-refactor (capture owned state, e.g. `Rc`/`Arc`, in the done-callback closure instead of `Box::into_raw` plus `Box::from_raw`) — ownership is passed through a `c_void` user-data pointer that a boxed closure could own directly.
- crates/libtransmission/src/announcer_http.rs:554,1118 — removable-with-refactor (give `tr_session::fetch` a `&self` signature with web state behind interior mutability, so no raw `*mut tr_session` is needed; cf. session.rs:3072) — the raw pointer exists only to avoid a `&mut` borrow across the call.
- crates/libtransmission/src/announcer_http.rs:1377,1386 — removable-with-refactor (keep the state as an owned `Rc<RefCell<...>>` captured by the callbacks, dropping the `*mut` reborrow helpers) — raw deref of the `Box::into_raw` pointer.
- crates/libtransmission/src/announcer_http.rs:1395 — removable-with-refactor (derive one `&tr_session` at function entry and pass it, instead of reborrowing `*mut tr_session` in `session_ref`) — the reborrow is only needed because `fetch` takes a raw pointer.
- crates/libtransmission/src/announcer_http.rs:1401 — removable-with-refactor (have `tr_webGetResponseStr` return `&'static [u8]` or `&'static CStr` instead of `*const c_char`; web_utils.rs:265) — the unsafe step is only a `cstr_to_sv` conversion of a static string.
- crates/libtransmission/src/announcer_http.rs:1407 — removable-trivially (append directly with the safe `tr_strbuf` append at tr_strbuf.rs:433 instead of `shim::copy` through a back-inserter) — the inserter only appends to a buffer that cannot fail.
- crates/libtransmission/src/announcer_http.rs:1413,1419 — removable-with-refactor (write a safe percent-encoder that appends to `&mut tr_strbuf` directly, not through an output iterator) — the `tr_urlPercentEncode*` calls require an unsafe back-inserter only to satisfy the iterator API.

## RUSTIFY
- crates/libtransmission/src/announcer_http.rs:109-127 — `verboseLog` emits one byte at a time through `beprint!`; build the escaped line once and emit it in a single call.
- crates/libtransmission/src/announcer_http.rs:393-410 — the announce query is formatted into a temporary `Vec` via `bformat!` and then copied into the strbuf; write directly into the buffer.
- crates/libtransmission/src/announcer_http.rs:366-368 — the info-hash is percent-encoded into a second temporary `tr_urlbuf` and then copied again; encode straight into `out`.
- crates/libtransmission/src/announcer_http.rs:456-466,476-486 — sized stack buffers filled through an out-parameter `display_name(ptr, len)`; return a slice or `String` instead.
- crates/libtransmission/src/announcer_http.rs:793,800 — `tr_pex::from_compact_ipv4/ipv6(ptr, len, null, 0)` is a raw-pointer C-style API; take `&[u8]`.
- crates/libtransmission/src/announcer_http.rs:827 — `from_compact_ipv4(value.as_ptr())` reads 4 bytes through a raw pointer; slice-based API would remove the pointer (the `len() == 4` guard at 825 already exists).
- crates/libtransmission/src/announcer_http.rs:809-814 — `is_some()` followed by `unwrap()`; use `if let Some(addr)`.
- crates/libtransmission/src/announcer_http.rs:232,1016 — magic `200 /* HTTP_OK */`; use a named constant.
- crates/libtransmission/src/announcer_http.rs:1051-1061,1084-1092 — manual `while i < n` index loops with `wrapping_add`; use `for i in 0..n` or `zip` over the rows.
- crates/libtransmission/src/announcer_http.rs:516,1076,1103 — manual memory management (`Box::into_raw` handed to a `c_void` user-data slot at 536/1107) where owned closure state would do.
- crates/libtransmission/src/announcer_http.rs:566 — `static use_curl_workaround` LazyLock caches a process-wide curl version lookup; acceptable, but a plain function call would be simpler.

## DRY / YAGNI / KISS
- crates/libtransmission/src/announcer_http.rs:163-177,648-658,923-931,1146-1155 — each `new` builds `let mut this = Self{..}; this`; return the struct expression directly.
- crates/libtransmission/src/announcer_http.rs:197,847,978,1308 — `#[repr(C)]` on Rust-only structs that hold `Vec`/`Option`/references; no FFI layout is needed.
- crates/libtransmission/src/announcer_http.rs:569-577 — `useAnnounceIP()` is checked in the outer condition and again inside; one check suffices.
- crates/libtransmission/src/announcer_http.rs:533-538,594-606,1104-1109 — three hand-written `FetchOptions` literals; factor a single constructor helper.
- crates/libtransmission/src/announcer_http.rs:214,286,991 — `primary_ip` is destructured and never used.
- crates/libtransmission/src/announcer_http.rs:827 — `out` returned by `from_compact_ipv4` is bound and never used.
- crates/libtransmission/src/announcer_http.rs:853,652 — `AnnounceHandler::row_` is initialised to `None` and never read or written again (dead field).
- crates/libtransmission/src/announcer_http.rs:1175-1177 — empty `else if cur_depth > 2 {}` arm; fold it into the surrounding condition.
- crates/libtransmission/src/announcer_http.rs:662,678,701,764 — each handler method sits in its own `impl AnnounceHandler` block; a single block is clearer.
- crates/libtransmission/src/announcer_http.rs:856-878 — `impl benc::Handler` forwards every method to an inherent method of the same name; the duplication could be removed by implementing the trait directly.

## COMPLEXITY
- crates/libtransmission/src/announcer_http.rs:282 `onAnnounceDone` — about 7 branches, nesting depth 4.
- crates/libtransmission/src/announcer_http.rs:359 `announce_url_new` — about 9 branches, about 130 lines.
- crates/libtransmission/src/announcer_http.rs:764 `AnnounceHandler::String` — about 8 branches (5-arm path chain plus nested `addr` and `len == 4` checks).
- crates/libtransmission/src/announcer_http.rs:701 `AnnounceHandler::Int64` — about 6 branches.
- crates/libtransmission/src/announcer_http.rs:1160 `ScrapeHandler::Key` — about 6 branches, nesting depth 3.
- crates/libtransmission/src/announcer_http.rs:1223 `ScrapeHandler::Int64` — about 7 branches.
- crates/libtransmission/src/announcer_http.rs:511 `tr_tracker_http_announce` — about 5 branches.

## REWRITE?
no — the file is a mechanical port of the C++ dispatch and benc handlers that mirrors upstream; the raw-pointer and `Box::into_raw` user-data lifetimes are the main cleanup, and they can be removed locally with owned closure state rather than a rewrite.
