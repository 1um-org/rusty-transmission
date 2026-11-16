# crates/libtransmission/src/announcer_common.rs
lines: 510 | unsafe: 0

## BUG?
- none.

## UNSAFE
- none.

## RUSTIFY
- crates/libtransmission/src/announcer_common.rs:75,81,87,93 — explicit `return` statements inside match arms that form the function's tail expression; the byte strings can be the arm values directly.
- crates/libtransmission/src/announcer_common.rs:266 — `compare_failed` returns a bare `i32` sign convention (negations at 284 and 291); `std::cmp::Ordering` or an `Ord` impl would type the result.
- crates/libtransmission/src/announcer_common.rs:352 — `TrMultiscrapeMax: u32` keeps a C-style name and forces `as usize` casts at 382,390,488,499; `const MULTISCRAPE_MAX: usize = 60` avoids them.
- crates/libtransmission/src/announcer_common.rs:355,357 — `shim::seconds` constants for timeouts; `std::time::Duration::from_secs(45)` and `from_secs(30)` are the idiomatic form if the shim is not otherwise needed.
- crates/libtransmission/src/announcer_common.rs:309,310 — `errmsg` and `warning` are `Vec<u8>` although the C++ comments call them human-readable; `String` is more idiomatic if they are always UTF-8 (not verified against the parser).

## DRY / YAGNI / KISS
- crates/libtransmission/src/announcer_common.rs:176,195 — hand-written `new()` plus `impl Default` duplicates field defaults for `tr_announce_request`; `#[derive(Default)]` would replace both (all field types implement Default).
- crates/libtransmission/src/announcer_common.rs:315,334 — same hand-written `new()` plus `impl Default` pattern, derivable for `tr_announce_response`.
- crates/libtransmission/src/announcer_common.rs:435,445 — same pattern, derivable for `tr_scrape_response_row`.
- crates/libtransmission/src/announcer_common.rs:386,395,494,506 — `new()` plus `impl Default` stays hand-written because `[T; 60]` has no `Default` impl; noted so it is not mistaken for duplication to remove.
- crates/libtransmission/src/announcer_common.rs:189,190,317,390,437 — `[0; 20]` literals hardcode the digest size instead of using `tr_sha1_digest_t`/`tr_peer_id_t` defaults.
- crates/libtransmission/src/announcer_common.rs:269,280 — bare nested `{ }` blocks and unneeded `let mut val` in `compare_failed`; flatten to `let val = ...; if val != 0 { return val; }`.
- crates/libtransmission/src/announcer_common.rs:55,58,61,64 — `pub use` pass-through re-exports of `announcer_http` functions add an indirection layer; removable if callers can import from `announcer_http` directly (not verified).
- crates/libtransmission/src/announcer_common.rs:157,297 — `tr_announce_request` derives `Debug` but `tr_announce_response` derives only `Clone`; inconsistent derive sets.

## COMPLEXITY
- none.

## REWRITE?
no — the file is type declarations, constants and re-exports; the findings are idiomatic cleanups (derive Default, Ordering, Duration, flattened blocks), not a rewrite.
