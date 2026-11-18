# RW03 fixer note (B45): benc parser + variant_benc parse half

last-1to1 sha for benc.rs: bd7484fe (benc.rs is rewritten wholesale: `//@ rewritten-from:`, `//|` lines dropped).

## What changed
- `benc.rs` (rewritten): `parse<'a, N, H: Handler<'a> + ?Sized>(input, stack, h) -> Result<usize, BencError>`; `BencError { kind: BencErrorKind, offset }` with `Display` = today's exact messages, `errno()`, and `BencErrorKind::code()` (the tr_error code: TooDeep is E2BIG there but EILSEQ in errno, as before; Cancelled has no message). `parse_with_error(.., &mut tr_error)` is the same plus: on failure other than Cancelled it fills the caller's tr_error and sets errno (the metainfo handler writes its own messages into `context.error`, so it needs that entry). Handler callbacks return `Result<(), Cancel>` (`Cancel::check(bool)` adapts the bool callbacks that remain). `ParserStack::push/pop` return `Result<_, BencErrorKind>`. The 7-way token loop is split into `parse_tokens` + `parse_token`. The old `setme_end` out-pointer is the returned offset (`Ok(end)` or `BencError::offset`); `tr_variant_serde::end_` is set from it for success and failure.
- `variant_benc.rs`: only `parse_benc` and the `Handler` trait impl (the owned-stack builder was already in place from UNS-12).
- `torrent_metainfo.rs`, `announcer_http.rs`: only the `Handler` trait impl blocks and the `parse` call lines (compiler-forced: announcer also has the ScrapeHandler impl and 2 call sites; metainfo's `parse_benc` call).
- Quirk kept on purpose: a failure on the last token while the input is exhausted inside a container reports "premature end-of-data reached" (what the old loop did).
- Kept: `Handler__Context` name and its `error` field (metainfo handlers use it ~15 times; RW-07 renames it to `Context<'a>`). The inherent bool callbacks of the handlers are unchanged.

## Tests
- `tests/benc_test.rs`: call shape adapted at 2 sites (`parse_with_error(..).is_ok()`), `ContextHandler` trait impl adapted; same assertions. `tests/variant_test.rs`: one call site (`bug32_benc_error`). Doctest `BasicHandler::key` (compile_fail E0597) adapted to the new `parse` signature, still passes.
- Added (module `rw03_parse_api` in benc_test.rs): `BencParse_errors_message_errno_offset` (all 8 error kinds: message, tr_error code, errno, offset), `BencParse_ok_returns_end_offset`, `BencParse_cancel_keeps_handler_error_and_sets_ecanceled`, `BencParse_context_offsets`.
- Evidence: filters benc_test variant_test torrent_metainfo_test torrent_magnet_test magnet_metainfo_test announcer: before 106 passed, after 110 passed (106 same names + 4 new), 0 failed. Logs: ci-logs/ut-B45-RW03-{before,after}.log. check --workspace --all-targets, clippy -D warnings, fmt --check clean; line-check OK on variant_benc, torrent_metainfo, announcer_http, tests/benc_test, tests/variant_test.

## Unsafe (grep -c unsafe), before/after
benc.rs 0/0, variant_benc.rs 0/0, torrent_metainfo.rs 39/39, announcer_http.rs 31/31, tests 0/0.

## Behaviour changes
None (same messages, tr_error codes, errno, end offsets; checked by the new tests and the unchanged suites). DEV rows: none needed.
DEV anchors moved/removed: `benc.001` (local_error rebinding, gone with the new API), `benc.003` second anchor ("set the error message too", now in `BencErrorKind` Display; the first benc.003 anchor stays), benc.002 anchors kept; torrent_metainfo.008 line unchanged. Paperwork: mark benc.001 superseded by RW-03; LEDGER benc.h: `1:1 mapping dropped (RW03), last-1to1:bd7484fe`.

## DEFERRED
- torrent_metainfo.rs: `Handler__Context<'a, '_>` rename to `Context<'a>` and bool callbacks to `Result<(), Cancel>` (RW-07). announcer_http.rs inherent callbacks stay bool.
