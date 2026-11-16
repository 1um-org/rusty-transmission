# crates/libtransmission/src/tr_lpd.rs lines 769-1569
lines: 801 | unsafe: 4

## BUG?
- crates/libtransmission/src/tr_lpd.rs:1265 — `/ size_per_hash` has no zero guard, and the `wrapping_sub` at 1263 would hide an underflow; a zero divisor would panic (unreachable with a non-empty hash, but unchecked).
- crates/libtransmission/src/tr_lpd.rs:1018 — uses `IPV6_ADD_MEMBERSHIP` where C++ line 912 uses `IPV6_JOIN_GROUP` (documented deviation tr_lpd.011); the two names are aliases on the platforms I know, so no behavior change is expected, but this is not verified on every target.

## UNSAFE
- crates/libtransmission/src/tr_lpd.rs:950 — FFI-required — `event_new` registers the libevent event with `self` as user data.
- crates/libtransmission/src/tr_lpd.rs:993 — removable-with-refactor (a safe `tr_address` accessor that matches on the family tag and returns the IPv4 address) — reads the `addr4` union field of `bind_address()`.
- crates/libtransmission/src/tr_lpd.rs:1043,1049 — FFI-required — `extern "C"` libevent callback whose raw `vself` pointer is cast back to `tr_lpd_impl`.

## RUSTIFY
- crates/libtransmission/src/tr_lpd.rs:771 — const generic over a raw `u8` (integer-as-enum); `ip_protocol as usize` indexing is repeated at 776, 1092, 1351 and 1370.
- crates/libtransmission/src/tr_lpd.rs:1250-1298 — C-style `while` loop over `ipp` with `wrapping_add` and a `'cont` labelled block; `for ip_protocol in [TR_AF_INET, TR_AF_INET6]` with `continue` is the idiomatic form.
- crates/libtransmission/src/tr_lpd.rs:1235-1243 — C++ bool comparator is adapted into `Ordering` by calling it twice; a key-based sort (`sort_unstable_by_key(|t| (t.activity, t.announce_after))`) is simpler if the fields are `Ord`.
- crates/libtransmission/src/tr_lpd.rs:1137,1151-1161 — `parsed.as_ref().unwrap()` (three uses at 1137, plus 1158 and 1161) and `peer_sockaddr` is checked for `None` then unwrapped inside the loop; one `let Some(..) = .. else { return; }` each removes all of them.
- crates/libtransmission/src/tr_lpd.rs:1258,1261,1337 — `makeAnnounceMsg` takes `&Vec<&[u8]>` and call sites pass `&Vec::new()`, `&vec![..]`; a slice parameter `&[&[u8]]` is the idiomatic type.
- crates/libtransmission/src/tr_lpd.rs:1373 — `announce.len() as i32 as isize` truncates through `i32` before comparing; comparing `res` against `announce.len()` as `usize` (after `res >= 0`) avoids the cast chain.
- crates/libtransmission/src/tr_lpd.rs:1441 — `#[repr(C)]` on `tr_lpd_impl` holding `Vec`, `Box<dyn Timer>` and `*mut dyn` fields; no C-side use is visible in this range, so the attribute only mimics C++ layout.
- crates/libtransmission/src/tr_lpd.rs:1444 — raw `*mut dyn tr_lpd__Mediator` mirrors the C++ `Mediator&` member; a lifetime-parameterised reference would remove the `transmute` at 607 and the unsafe derefs at 699 and 704 (outside this range).
- crates/libtransmission/src/tr_lpd.rs:1457-1462 — `create` returns `Option<Box<dyn tr_lpd>>` but always returns `Some` (1460); returning `Box<dyn tr_lpd>` directly is simpler.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_lpd.rs:1387-1439 — 14 consecutive single-constant `impl tr_lpd_impl { const .. }` blocks; one impl block holds them all.
- crates/libtransmission/src/tr_lpd.rs:1423 — `MaxIncomingPerUpkeep` re-types the 5 s of `DosInterval` (1411) by hand; the `[gap]` comment at 1422 admits it must be kept in sync manually.
- crates/libtransmission/src/tr_lpd.rs:1436-1438 — `AnnounceScope` is a pure alias of `TtlSameSubnet` (1434); one constant is enough.
- crates/libtransmission/src/tr_lpd.rs:1257-1261 — a full announce message is built twice per protocol per upkeep (empty, then with one hash) just to measure the per-hash size.
- crates/libtransmission/src/tr_lpd.rs:1214-1243 — comparator logic is duplicated: the sort closure calls `TorrentComparator` twice per comparison.
- crates/libtransmission/src/tr_lpd.rs:997-1003,1021-1027 — the IPv4 and IPv6 join blocks repeat the same TTL/IF/LOOP `sys_setsockopt` sequence; a small table or helper would remove the duplication.
- crates/libtransmission/src/tr_lpd.rs:965-1032 — the `if constexpr` trait glue (two traits, one struct, four impls) exists only to branch on the const `ip_protocol`, which a plain `if ip_protocol == TR_AF_INET6` would handle (the D-072(1) choice is noted, but the glue is still more machinery than the branch needs).
- crates/libtransmission/src/tr_lpd.rs:1503-1504,1517-1518 — the two UDP-socket test setups repeat the same `UdpSocket::bind` plus `set_read_timeout` lines (1503-1504 and 1517-1518).

## COMPLEXITY
- crates/libtransmission/src/tr_lpd.rs:771 `initImpl` — about 8 branch points (early `return false` at 793, 801, 809, 819, 830, 851, 860), nesting depth 2.
- crates/libtransmission/src/tr_lpd.rs:1175 `announceUpkeep` — about 10 branch points across the closures, sort comparator, `while`, labelled block and `for`; nesting depth 4 (1251 → 1252 → 1290).
- crates/libtransmission/src/tr_lpd.rs:1058 `onCanRead` — about 11 branch points, including the four-term `||` chain at 1137; nesting depth 3.
- crates/libtransmission/src/tr_lpd.rs:1337 `sendAnnounce` — about 4 branch points, nesting depth 1.

## REWRITE?
no — this is a line-by-line port with documented deviations; the cleanups above (Option unwraps, loop shape, comparator, trait glue, constant layout) are local and do not need a rewrite.
