# crates/libtransmission/src/quark.rs lines 1029-2242
lines: 1214 | unsafe: 0

## BUG?
- none — the 220 chained `pub const TR_KEY_*: tr_quark = PREV + 1` items (crates/libtransmission/src/quark.rs:1029-1467) form one unbroken chain with no duplicate names, and their order matches the C++ enum mirror at lines 1030-1468.

## UNSAFE
- none — no `unsafe` tokens appear in lines 1029-2242.

## RUSTIFY
- crates/libtransmission/src/quark.rs:1029-1467 — integer-as-enum: 220 chained `+ 1` constants emulate the C++ anonymous enum; a `#[repr(u32)]` enum with explicit discriminants would express the same values directly.
- crates/libtransmission/src/quark.rs:1469 — sentinel: `TR_N_KEYS` is a magic end value used as the array length; deriving the count from the enum (or a `Count` variant) avoids a hand-maintained sentinel.

## DRY / YAGNI / KISS
- crates/libtransmission/src/quark.rs:1029-1467,2243 — key order is stated three times (the `+ 1` chain, the `//|` C++ enum mirror, and the `MyStatic` string table at 2243), so any insertion must be edited in all three places.
- crates/libtransmission/src/quark.rs:1470-2242 — about 770 lines of `//|` mirror comments copy upstream `quark.h` and `quark.cc` text verbatim, duplicating `upstream/` and carrying no logic.
- crates/libtransmission/src/quark.rs:1471,1479,1487,1495,1504-1525 — the `// [no-equivalent: ...]` annotation is repeated after nearly every `//|` line, adding noise on top of the mirror blocks.

## COMPLEXITY
- none — lines 1029-2242 contain no functions or control flow, only constants and comments.

## REWRITE?
no — the range is declarative constants plus comments and is internally consistent; only the chained-constant encoding could be modernized, as a small local change.
