# B65 RS-07 fixer note (announcer_http, announce_list, announcer_common)

Behaviour unchanged. Golden tests (module `rs07_golden` in each of the three files, 10 tests) written first and passed on unchanged code (`ci-logs/gr-B65-RS-07-before.log`), pass after (`gr-B65-RS-07-after.log`).

## Done
- `#[repr(C)]` dropped: announcer_common (5 types), announcer_http (4: http_announce_data, AnnounceHandler, scrape_data, ScrapeHandler), announce_list (2).
- `#[derive(Default)]` for tr_announce_request, tr_announce_response, tr_scrape_response_row, tr_announce_list__tracker_info, tr_announce_list; `new()` kept as `Self::default()` (many callers). tr_scrape_request/tr_scrape_response keep a manual `new()` (60-element arrays have no `Default`).
- Dead: the three unused `primary_ip` locals (announcer_http) and `AnnounceHandler::row_` (no caller; ScrapeHandler.row_ is live).
- Loops: `while`/wrapping_add loops in `scrape_url_new` and `tr_tracker_http_scrape` are `for` loops.
- announce_list: `find`/`find__2` take `&self`, return `Option<usize>` (let-else at the three callers); `is_addable` helper replaces the URL validation prelude of `add__2` and `replace`; `get_tier`/`can_add` compare against the stored `announce_parsed` instead of re-parsing (removes two unwraps; UB-announce_list-002/003 tag lines kept); `announce_to_scrape` via `rposition().filter(starts_with)` + `concat`; `parse` uses `strip_suffix(b"\r")` and `*self = scratch` (no clone); `Ord`/`PartialOrd`/`Eq` on tracker_info (delegating to `compare`), `partition_point` uses `<`; `is_some_and`/`map_or` in `nextTier`, `to_string`, `get_tier`.

## Skipped (reason)
- `-1` -> `Option` mapped at RPC: the `-1` sentinel lives in announcer.rs (RW-20, not editable here); none in my three files.
- `StopKey`, `StopsCompare::operator_call`, `row_` in announcer.rs, tier `Option` returns: announcer.rs, held by RW-20.
- `compare_failed -> Ordering`: also called from announcer_udp.rs (RW-21, not on my list); `MULTISCRAPE_MAX: usize`: used in announcer.rs.
- `FetchOptions` constructor / `Clone`: type is in web.rs (not mine); only one field-by-field copy is left in announcer_http, kept.
- `Handler` direct impl and one `impl` block per type: moves code out from under `//|` lines (D-7102).
- `remove_at`: reduced to a one-line `Vec::remove` after the let-else, nothing left to share.
- `operator_lt`/`operator_eq`/`operator_ne`/`compare` removal: pub API with callers (`operator_ne` in session.rs), stay for DC-03.
- Empty `else if` arm and double `useAnnounceIP()` check: no longer present at current code (single `use_announce_ip` local).
- Tests: no change to existing tests (`&[&str]` fixtures reorder `//|` lines in `announce_list_test.rs`).

## Unsafe (raw `grep -c unsafe`, before -> after)
announcer_http 9 -> 9, announce_list 1 -> 1, announcer_common 0 -> 0. Removed 0, moved 0.

## Removed vs moved (D-685)
Removed: 3 `primary_ip` lets, `row_` field+init, 2 `Default` impls blocks x3 (collapsed to derive), 3 hand-written struct literals in `new()`. Moved: none.

## Tests
check --workspace --all-targets, clippy -D warnings, fmt --check: clean. `cargo test -p libtransmission --lib` (container): rs07_golden 10, announce 99 (1 ignored, pre-existing), announcer_http 2, announce_list 42, bug40 6, rw20 9; all pass. `git diff 07a54259 | grep '^[-+] *//[|@]'` empty. No DEV row needed.

## Part 2: announcer.rs items (after RW-20 fix1)
- `StopKey(tr_announce_request)` newtype, the key of `tr_announcer_impl::stops_` (`BTreeSet<StopKey>`); `PartialEq/Eq/PartialOrd/Ord` moved from `tr_announce_request` to `StopKey` (same `StopsCompare::compare` ordering), so the request type itself no longer has a hidden ordering. `flushCloseMessages` announces `&stop.0`.
- `StopsCompare::operator_call` removed: no caller in the tree, the struct is private (not public API). Only the Rust lines went; the `//|` comment lines of the C++ `operator()` are unchanged.
- `row_`: no such item in announcer.rs (only `response.row_count` fields of the transport structs); nothing to do.
- Skipped: `-1` -> Option (needs rpcimpl.rs, track A).
- Unsafe announcer.rs: 82 before, 82 after (removed 0, moved 0 in this part). Behaviour unchanged.
