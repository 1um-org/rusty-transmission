# crates/libtransmission/src/tests/lpd_test.rs
lines: 427 | unsafe: 11

## BUG?
- crates/libtransmission/src/tests/lpd_test.rs:127-128 — `timerMaker()` turns the raw `session_` pointer into a `&mut dyn TimerMaker` with an unbounded lifetime, so nothing ties that aliasing to the fixture's session lifetime.
- crates/libtransmission/src/tests/lpd_test.rs:204 — `tr_sha1::digest((tr_rand_obj::<[u8; 256]>(),))` wraps the array in a 1-tuple, whereas the C++ line passes it directly; check the `digest` signature, this looks like a transpile artifact.

## UNSAFE
- crates/libtransmission/src/tests/lpd_test.rs:128,226,242,265,284,330,354,408 — removable-with-refactor (give `MyMediator` a `&'a mut tr_session` and expose a safe session accessor from the fixture instead of a `*mut tr_session`) — each block dereferences the raw session pointer only to reach `timerMaker()` or `event_base()`.
- crates/libtransmission/src/tests/lpd_test.rs:143,339,419 — removable-with-refactor (own the info-hash bytes in `TorrentInfo`, e.g. `Vec<u8>`, instead of a raw `*const [u8]` into test-local storage) — each block dereferences a raw slice pointer into a local.

## RUSTIFY
- crates/libtransmission/src/tests/lpd_test.rs:183 — `session_: *mut tr_session` raw pointer field; a lifetime-bound `&mut tr_session` removes the pointer (see UNSAFE).
- crates/libtransmission/src/tests/lpd_test.rs:249,291,362 — `slice_from_raw_parts(std::ptr::null(), 0)` used as an "unset" placeholder; `Option<&[u8]>` or an owned buffer expresses that directly.
- crates/libtransmission/src/tests/lpd_test.rs:251,308,379 — raw `as *const [u8]` cast of a local `Vec` stored in a struct; a borrowed slice with a lifetime or owned bytes is the idiomatic form.
- crates/libtransmission/src/tests/lpd_test.rs:296-317,367-388 — counted `while i < len` loop with `i.wrapping_add(1)` filling two parallel arrays; `for (hash, info) in hashes.iter_mut().zip(infos.iter_mut())`.
- crates/libtransmission/src/tests/lpd_test.rs:416 — `if cond { 1 } else { 0 }`; `usize::from(cond)` says the same.
- crates/libtransmission/src/tests/lpd_test.rs:270,272,340,420 — `contains(...) as usize` bool-to-int casts inside `EXPECT_EQ!`; `usize::from(...)` or comparing bools directly.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/lpd_test.rs:223-226,239-244,281-286,351-356 — the mediator construction, `tr_lpd::create`, and `EXPECT_TRUE(lpd_a)` block is repeated four times (HelloWorld included).
- crates/libtransmission/src/tests/lpd_test.rs:249,291,362 — the same `tr_lpd__Mediator__TorrentInfo` default literal is written out three times.
- crates/libtransmission/src/tests/lpd_test.rs:296-317 and 367-388 — the per-torrent setup loop is duplicated verbatim between `canMultiAnnounce` and `DoesNotReannounceTooSoon`.
- crates/libtransmission/src/tests/lpd_test.rs:267,331,409 — the same `waitFor(|| !found_.is_empty(), 1s)` call is repeated three times.
- crates/libtransmission/src/tests/lpd_test.rs:70-166 and 190-198 — each C++ method sits in its own one-method `impl MyMediator` block, and the trait impl at 190-198 forwards each method to a same-named inherent method; two parallel method sets with no added logic.
- crates/libtransmission/src/tests/lpd_test.rs:36-37 — `use crate::tr_lpd::tr_lpd;` is already covered by the glob import on line 37.
- crates/libtransmission/src/tests/lpd_test.rs:72,172,178 — `allows_lpd_` and `found_returns_` are fixed at `true` and never varied anywhere in this file.

## COMPLEXITY
- none

## REWRITE?
no — the port is a faithful mechanical translation; the cleanups are local (raw pointers, index loops, repeated setup).
