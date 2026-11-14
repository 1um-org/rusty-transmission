# RF4c-2 applied: review-fix for torrent_magnet.rs, stubs/session.rs (C6), stubs/torrent.rs (cosmetic), DEV torrent_magnet.105 withdrawal

Findings: `docs/phase2/w4-reviews/R4c-2.md`. Rulings: D-084 (R4c-2 C1-C10). Not touched: `handshake.rs` (RF4c-1). `DEVIATIONS.md` committed as a whole file (D-061, D-066); the handshake lines that RF4c-1 may add ride along.

## torrent_magnet.rs
- T1 (:554, `std::move` on a field → `std::mem::take`) → applied: `*error.as_deref_mut().unwrap() = std::mem::take(&mut serde.error_);`. `:556` kept as `tr_error::new()`. No DEV (rule form; `tr_error: Default`).
- T2 (:686, `std::slice::from_raw_parts` → `shim::slice_from_raw_parts`) → applied. SAFETY line above kept.
- T3 (:687, `copy_from_slice` → `shim::copy_n`, C10) → applied: `shim::copy_n` has `OutputIt<T> for *mut T` (`shim/iter.rs:26`), so the destination is the bounds-checked sub-range `dst = &mut self.metadata_[a..b]` (the range check that `copy_from_slice` gave is kept), written via `dst.as_mut_ptr()`, with a SAFETY note above the `unsafe` call.
- T4 (:844, :853, `tr_torrentGetMagnetLink` / `…ToBuf` take `*const tr_torrent`) → applied per C2: the C-API declaration is only a re-export in `transmission.rs` (`:1503`, `:1509`), so R4.13 applies: `tor: &tr_torrent`. The inner `unsafe { (*tor).magnet() }` and its SAFETY note are removed (`tor.magnet()`). No caller outside the file.
- T5 (:534 tag, `torrent_magnet.105`) → applied: tag removed; DEV entry withdrawn (`WITHDRAWN torrent_magnet.105 | …` in DEVIATIONS.md).
- T6 (:546 `info_dict_v`, :625 `msg`, :730 `tor`) → applied: `let mut` (D-075(a)). `:714` and `:784` (`auto&`) left as they are (C5).
- T7 (:171, `use libc;` with no remaining use) → applied: line removed.
- T8 (DEVIATIONS table line numbers and upstream refs, torrent_magnet.002–.009) → applied: table line column reset to the code line under each tag; `torrent_magnet.003` upstream `torrent-magnet.cc:184` → `:104`; `torrent_magnet.004` `:198` → `:118`. `.002`, `.005`–`.009` upstream refs were already right.
- C6 (`tr_session::queue_session_thread(self.session, …)` at the call, no DEV) → applied: `// [deviation: torrent_magnet.107]`, a SAFETY note, and the call wrapped in `unsafe { … }` (D-068(a) order: tag, SAFETY, code).

## stubs/session.rs (C6)
- `queue_session_thread` → `pub unsafe fn queue_session_thread<F: FnOnce() + 'static>(this: *mut tr_session, func: F)` (raw receiver, W5 keeps it). A `// SAFETY:` note is added above the `unsafe fn` (CI count-unsafe requires it). `session.005` description updated to the raw-receiver form.

## stubs/torrent.rs (cosmetic, T9)
- `metadata_download_` → `pub(crate)` (upstream private, named from `torrent_magnet.rs`). `torrent.005` tag unchanged.

## DEVIATIONS.md
- `torrent_magnet.105` → `WITHDRAWN torrent_magnet.105` (rule-mandated: `tr_sha1::digest` is variadic, R4.6).
- `torrent_magnet.107` added (new): unsafe raw-receiver call to `queue_session_thread` at `torrent_magnet.rs:728` (D-081, D-084 C6), upstream `torrent-magnet.cc:316`, class compile.
- `torrent_magnet.002`–`.009` table lines and `.003`/`.004` upstream refs corrected (T8); `session.005` description (C6).

## Not applied
- None. Rulings C1, C3, C4, C7, C8, C9 need no change (accepted as used per D-084); C5 needs no change.

## Counts
- Applied: 10 review findings (T1–T9, with T5/T10 as one change) plus C6 (session stub, call site, DEV .107): 11 changes in total.
- Not applied: 0.
- DEV ids: new `torrent_magnet.107`; withdrawn `torrent_magnet.105`.

## Evidence
- `scripts/ci.sh` (through `scripts/ci-inner.sh`, under the D-064 cargo lock): `CI PASSED` (`ci-logs/ci-run-p2w4-RF4c-2.log`). The first run failed only on `count-unsafe` for the new `unsafe fn` stub (fixed by the SAFETY note above it). `line-check` on `torrent_magnet.rs`: `OK (2 sections, 467 lines)`.
- `cargo test --workspace` in the dev container (`scripts/dev.sh cargo test --workspace`, `ci-logs/cargo-test-p2w4-RF4c-2.log`): **470 passed, 0 failed, 9 ignored**. A host-side `cargo test` fails in `tr-libevent-sys` (cmake on macOS); the dev container is the authoritative run, as in CI.
- pass-compare over the 33 files of the BF4b/BF4c log (`ci-logs/pass-compare-p2w4-RF4c-2.log`): **293 expected, 293 passed, 0 failed, 0 missing**, 7 extra (as before).

## Rulebook notes (for COORD)
- The `unsafe fn` stub (`stubs/session.rs`) needs a `// SAFETY:` line above it under `count-unsafe`; the rulebook does not say whether the stub form or the `# Safety` doc form is used. Precedent in the same file (`unique_lock`) uses the `// SAFETY:` line.
