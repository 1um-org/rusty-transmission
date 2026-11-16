# crates/libtransmission/src/transmission.rs lines 1-1297
lines: 1297 | unsafe: 0

## BUG?
- crates/libtransmission/src/transmission.rs:599,816,1211 — `tr_rpc_func`, `tr_altSpeedFunc` and `tr_fileFunc` are plain Rust-ABI `fn` pointers, but the C header signatures they mirror need the C calling convention, so a C-side callback would be invoked with a mismatched ABI.
- crates/libtransmission/src/transmission.rs:368 — the C++ default `timeout_secs = 15` is not carried over, and `tr_sessionClose(session, timeout_secs: usize)` (session.rs:6581) has no default, so every caller must pass it.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/transmission.rs:124-137,139-150,152-163,551-576,578-592,709-724,729-742,783-808,1000-1014,1092-1105 — C++ enums are modeled as `#[repr(transparent)]` newtypes over u8/i8 with consts chained via `.0 + 1`, where a `#[repr(u8)] enum` with explicit discriminants would give exhaustive matching; `tr_sched_day` and `tr_rpc_callback_status` are bit sets and can stay newtypes.
- crates/libtransmission/src/transmission.rs:167-170 — `TR_RATIO_NA`/`TR_RATIO_INF` are bare i8 sentinels for a ratio stored as f32 (line 634), where `Option<f32>` or an enum would avoid magic values.
- crates/libtransmission/src/transmission.rs:599,816,1211,1228 — fn-pointer plus `*mut c_void` user_data pairs; line 1228 already uses `Option<Box<dyn FnMut>>`, so closures would replace the raw user_data in the other three.
- crates/libtransmission/src/transmission.rs:120,122,212,234,236,240,242,246,248,252,258-263,1077 — C-string macros are carried as `&[u8]` byte literals; `&'static str` fits unless a C-facing consumer needs raw bytes.
- crates/libtransmission/src/transmission.rs:1296-1297 — `TR_LOC_MOVING`/`TR_LOC_DONE` are untyped `u8` consts while every other enum in the chunk is a newtype (torrent.rs casts them with `as i32`); `TR_LOC_ERROR` is at line 1298, outside this chunk.

## DRY / YAGNI / KISS
- crates/libtransmission/src/transmission.rs:19 — `use libc;` is never used in this file.
- crates/libtransmission/src/transmission.rs:44 — `use crate::tr_macros::*;` is unused here, since the chunk contains no macro invocations.
- crates/libtransmission/src/transmission.rs:78-87 — the manual `Default` impl only delegates to `new()`, which `#[derive(Default)]` or dropping `new()` would replace.
- crates/libtransmission/src/transmission.rs:136,149,162,575,591,723,741,807,1013,1102 — the same eight-trait derive line is repeated ten times for the newtype enums.
- crates/libtransmission/src/transmission.rs:235-238,241-244,247-254,259 — each default is declared twice (a `TR_DEFAULT_*_STR` byte string and a typed `TrDefault*` integer) with the value spelled out by hand, and line 259 restates the URL literal from line 240.

## COMPLEXITY
- none

## REWRITE?
no — the chunk is almost entirely `pub use` re-exports and constant declarations; the fixes are local type and import changes, not a rewrite.
