# crates/libtransmission/src/benc.rs
lines: 969 | unsafe: 6

## BUG?
- crates/libtransmission/src/benc.rs:265 — `key()` rebuilds `&[u8]` from a stored `*const [u8]` with an unbounded lifetime, so a returned key can dangle once the input stream is gone.
- crates/libtransmission/src/benc.rs:216 — `Key()` stores a raw pointer to the key slice with no lifetime tie to the handler, so nothing enforces the "stream outlives handler" rule that upstream's string_view only documents.
- crates/libtransmission/src/benc.rs:370 — `keys_[self.depth_]` panics once handler depth reaches `MaxDepth`; the parser's own limit (line 606) is independent, so mismatched generic depths panic where upstream is UB.
- crates/libtransmission/src/benc.rs:691 — empty input sets `err = EILSEQ` without `error.set`, so the caller's `tr_error` stays unset (matches upstream line 690, but loses the message).
- crates/libtransmission/src/benc.rs:84 — `tokenSpan()` and `raw()` on a Context whose pointers are still null call `offset_from` on null, which violates its contract; unreachable via `parse()` because `setTokenSpan` always runs first.
- crates/libtransmission/src/benc.rs:529 — `tokenWalked()` indexes `stack[self.depth]` unchecked, so `ParserStack<0>` panics on the first top-level scalar.
- crates/libtransmission/src/benc.rs:680 — `context.error` is a raw pointer derived from a reborrow of `error`, which `parse()` then uses directly (e.g. line 719); harmless while `context.error` is never read here, but a stacked-borrows hazard if a handler dereferences it.

## UNSAFE
- crates/libtransmission/src/benc.rs:84,100,118 — removable-with-refactor (store token_begin/token_end as usize byte offsets into the stream and slice with safe indexing) — pointer arithmetic (`offset_from`, `add`, `slice_from_raw_parts`) only exists to express spans that offsets express safely.
- crates/libtransmission/src/benc.rs:265 — removable-with-refactor (make `BasicHandler` generic over a lifetime and store `Option<&'a [u8]>` keys) — dereferences a stored raw pointer to re-create a slice.
- crates/libtransmission/src/benc.rs:727,865 — removable-trivially (compute consumed length as `before.len() - benc.len()` in safe code) — `offset_from` between two pointers into the same slice that a length difference already expresses.

FFI-required: none.

## RUSTIFY
- crates/libtransmission/src/benc.rs:654-660,919-921 — `parse()` returns `bool` and uses out-params `setme_end` and `tr_error`; a `Result<usize, Error>` returning the consumed length is the idiomatic form.
- crates/libtransmission/src/benc.rs:657,729-735,866-876 — handler callbacks return `bool` and the ECANCELED sentinel is threaded through `err`; `Result<(), Canceled>` with `?` would replace it.
- crates/libtransmission/src/benc.rs:683-701,707-905 — the `err` int plus `'sw` labeled block and break-driven state machine is C control flow; early `return Err(..)` / `?` removes it.
- crates/libtransmission/src/benc.rs:575,585,609,719,857,899,941,955,929,943 — errno codes plus C-string messages (`c"..."`) and `set_errno` globals; a typed error enum with `Display` would replace them.
- crates/libtransmission/src/benc.rs:480-485 — `ParentType` is a `u8` newtype with consts; `enum ParentType { Array, Dict }` is the idiomatic form.
- crates/libtransmission/src/benc.rs:137-144,392-396,627-630 — `*const c_char` stream/token pointers and `*const [u8]` keys; byte offsets and `&'a [u8]` remove the raw pointers.
- crates/libtransmission/src/benc.rs:307-318 — manual `while i <= depth` loop; `(0..=self.depth())` with `map`/`collect` is the idiomatic form.
- crates/libtransmission/src/benc.rs:329-356,431-470 — `pathStartsWith`/`pathIs` use a counter-mutating closure and a macro-generated variadic tuple emulation; a `&[Option<&[u8]>]` expected-keys slice with `zip` is simpler.
- crates/libtransmission/src/benc.rs:166-173 — PascalCase trait methods (`Int64`, `StartDict`, ...) mirror C++ names; snake_case is idiomatic.

## DRY / YAGNI / KISS
- crates/libtransmission/src/benc.rs:36-41,50-53 — nested `pub mod benc` / `pub mod r#impl` and a `pub use` re-export of `ParseInt`/`ParseString` from variant_benc.rs add indirection that mirrors C++ namespaces only.
- crates/libtransmission/src/benc.rs:408-430 — every `Handler` trait method forwards to an inherent method of the same name; implement the trait directly and drop the duplicate inherent methods.
- crates/libtransmission/src/benc.rs:181-402 — each `BasicHandler` method sits in its own `impl<const MaxDepth: usize>` block (about 20 blocks for one struct); one block would do.
- crates/libtransmission/src/benc.rs:398-407,632-644 — `new()` duplicates `Default::default()` on both `BasicHandler` and `ParserStack`.
- crates/libtransmission/src/benc.rs:716-719,854-857,898-899,938-941,953-955 — five near-identical `err = ...; error.set__3(err, "...")` pairs; a single helper removes the repetition.
- crates/libtransmission/src/benc.rs:84,100,184,194,206,230,254,275,285,320,519,550,620,964 — `return x;` as a tail expression (clippy `needless_return`).
- crates/libtransmission/src/benc.rs:67-74 — `let mut this = Self{..}; this` can be a direct struct literal.
- crates/libtransmission/src/benc.rs:290-294 — `ArrayKey` constant has no use in this file.
- crates/libtransmission/src/benc.rs:548-553 — `current__2(&self)` is a read-only duplicate of `current()` with no caller in this file.
- crates/libtransmission/src/benc.rs:135,390,493,625 — `#[repr(C)]` on Rust-only structs; keep only if a C caller needs the layout.
- crates/libtransmission/src/benc.rs:408-430 and 181-402 — the `BasicHandler__Arg`/`__Args` trait pair (432-470) adds two traits and a macro where a slice would do.

## COMPLEXITY
- crates/libtransmission/src/benc.rs:654 `parse` — roughly 25 branches (loop, 4 match arms, about 17 `if`/`else`, 1 `?`-style early break), nesting depth 5 (loop > labeled block > match > if/else > inner if).

## REWRITE?
yes — `parse()` is a line-by-line C++ transliteration built on raw-pointer spans, errno sentinels and out-params; a safe slice-offset parser returning `Result` would remove all six unsafe blocks and the `err` state machine while keeping the same grammar, and the existing tests cover the behavior.
