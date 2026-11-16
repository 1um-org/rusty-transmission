# crates/libtransmission/src/tr_lpd.rs lines 1-768
lines: 768 | unsafe: 19

## BUG?
- crates/libtransmission/src/tr_lpd.rs:210 — `sys_bind` passes the caller's `sslen` straight to `libc::bind` with no clamp to `size_of::<sockaddr_storage>()` (unlike `copy_sockaddr` at 266), so a safe fn can make the kernel read past the `ss` reference for a large length.
- crates/libtransmission/src/tr_lpd.rs:215 — `sys_recvfrom` lets the kernel write up to `*fromlen` bytes into `from` with no check that `*fromlen` fits in `sockaddr_storage`; the SAFETY comment at 214 pushes that obligation onto callers, and the call site at 1092 relies on it.
- crates/libtransmission/src/tr_lpd.rs:249 — `torrent_info_hash_str` dereferences the raw `*const [u8]` stored in `TorrentInfo` (line 71), so the returned slice is tied only to the borrow of `tor`, not to the mediator-owned storage it points into.
- crates/libtransmission/src/tr_lpd.rs:635,639 — `announce_timer_` and `dos_timer_` are `Option` fields that are `unwrap()`ed right after assignment from `create__2` (618-625); a `None` panics, whereas upstream initialises both members directly.
- crates/libtransmission/src/tr_lpd.rs:284 — `ipp_t` is hard-coded to `u8` where upstream uses `std::underlying_type_t<tr_address_type>` (line 283); the `n_success` counter at 708 inherits that width.

## UNSAFE
- crates/libtransmission/src/tr_lpd.rs:200,205,210,215,220,225,234,239,244,268 — FFI-required — thin wrappers over libc socket, setsockopt, bind, recvfrom, sendto, libevent, `tr_strerror` and `tr_socket_address::from_sockaddr`; each is the single unsafe call for its function.
- crates/libtransmission/src/tr_lpd.rs:249 — removable-with-refactor (store the info-hash as an owned or borrowed slice in `TorrentInfo` instead of `*const [u8]`) — removes the raw deref and its lifetime hazard.
- crates/libtransmission/src/tr_lpd.rs:259 — removable-with-refactor (explicit per-type zero initialisation of each libc struct in place of the `c_plain!` macro) — libc structs have no `Default`, so this replaces one unsafe call with field-by-field construction.
- crates/libtransmission/src/tr_lpd.rs:607,699,704 — removable-with-refactor (make `tr_lpd_impl<'a>` hold `&'a mut dyn tr_lpd__Mediator` instead of a raw pointer with an erased lifetime) — the transmute and both raw derefs exist only to hide the mediator lifetime, which the `'static` trait-object box forces.
- crates/libtransmission/src/tr_lpd.rs:617,620,624,645 — removable-with-refactor (build the `Box<Self>` first and wire the two timers through a safe handle such as `Rc<RefCell<_>>` or a weak reference) — the leaked `this_ptr` is shared with the timer closures only to get a self-pointer before the box exists.

## RUSTIFY
- crates/libtransmission/src/tr_lpd.rs:440,489,518,550,567 — `sv_find` signals "not found" with a `usize::MAX` sentinel; return `Option<usize>` and match on it.
- crates/libtransmission/src/tr_lpd.rs:447,466,495 — `tr_num_parse` takes an out-param `walk` (`Some(&mut walk)`) and the result is then checked with `is_some()` and re-read with `unwrap()` at 450, 469, 498; a single returned `(value, rest)` or `if let` removes the pair.
- crates/libtransmission/src/tr_lpd.rs:339 — `info_hash_strings: &Vec<&[u8]>` parameter should be `&[&[u8]]`.
- crates/libtransmission/src/tr_lpd.rs:71 — `info_hash_str: *const [u8]` is a C-style raw pointer; a `&'a [u8]` (or owned `Vec<u8>`) field is the idiomatic form.
- crates/libtransmission/src/tr_lpd.rs:603,645 — `Box::into_raw` / `Box::from_raw` manual memory management for the object returned by `new`.
- crates/libtransmission/src/tr_lpd.rs:715,717,738,740 — `TR_AF_INET.0 as usize` integer-as-index into `mcast_sockets_`; an indexed array keyed by an enum-like family type avoids the raw integer.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_lpd.rs:709,732 — the two `initImpl` failure arms (709-730 and 732-753) are the same block with the family changed; a loop over both families removes the duplication.
- crates/libtransmission/src/tr_lpd.rs:439,488,517,549 — four copies of the "find key, check not-found, parse" pattern; a shared helper would hold the find logic once.
- crates/libtransmission/src/tr_lpd.rs:448,467,496 — `tr_strv_starts_with` and `tr_strv_starts_with__2` both test a prefix; one generic helper covers both.
- crates/libtransmission/src/tr_lpd.rs:407,418 — `ParsedAnnounce::new()` is duplicated by a manual `impl Default`; `#[derive(Default)]` (if `tr_port` supports it) removes both.
- crates/libtransmission/src/tr_lpd.rs:395 — `#[repr(C)]` on `ParsedAnnounce`, which holds `Vec` and slices and has no FFI use; the attribute is unnecessary.
- crates/libtransmission/src/tr_lpd.rs:117 — `pub trait tr_lpd {}` is an empty placeholder with no methods in this chunk; confirm it is used before keeping it.
- crates/libtransmission/src/tr_lpd.rs:378 — `[ret, b"\r\n\r\n".to_vec()].concat()` allocates a second buffer; `ret.extend_from_slice(b"\r\n\r\n")` followed by `ret` does the same without the copy.
- crates/libtransmission/src/tr_lpd.rs:305,378,585,756 — explicit `return` on the final expression of each function is a style leftover from the C++ form; the tail expression is idiomatic.
- crates/libtransmission/src/tr_lpd.rs:435,484,513,542 — one `mut key` variable is reassigned four times; separate constants per header name remove the mutable state.
- crates/libtransmission/src/tr_lpd.rs:728,751 — `n_success` counter with `wrapping_sub` is a count of two booleans; a bool `and` of the two init results is simpler and cannot wrap.
- crates/libtransmission/src/tr_lpd.rs:136 — `use libc;` is redundant under the 2018+ edition, where `libc::` paths already resolve.

## COMPLEXITY
- crates/libtransmission/src/tr_lpd.rs:426 parseAnnounceMsg — about 12 branches (four find-checks, three parse-checks with else returns, the Infohash loop and its inner check), nesting depth 4 at 543-582.
- crates/libtransmission/src/tr_lpd.rs:706 init — about 4 branches, two of them near-identical arms (709-730, 732-753).
- crates/libtransmission/src/tr_lpd.rs:602 tr_lpd_impl::new — about 3 branches plus two unsafe timer closures and the leaked-box setup; nesting depth 2.

## REWRITE?
no — this is a faithful, mostly idiomatic port of a small parser and socket module; the problems are local (sentinel returns, duplicated init arms, raw-pointer lifetime erasure), not structural.
