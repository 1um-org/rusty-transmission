# crates/libtransmission/src/api_compat.rs lines 1-987
lines: 987 | unsafe: 0

## BUG?
- none

## UNSAFE
- none (no `unsafe` in lines 1-987; the first unsafe block is at line 1312, outside this chunk)

## RUSTIFY
- crates/libtransmission/src/api_compat.rs:847,909 — `guess_error_code` returns `Error::Code::default()` (SUCCESS, value 0) as the no-match sentinel, mirroring C++ `return {};`; `Option<Error::Code>` would separate no-match from the explicit "success" case at 856-858.
- crates/libtransmission/src/api_compat.rs:895-906 — manual `for` loop with early return over `Phrases`; `Phrases.iter().find(...).map(|(_, code)| *code).unwrap_or_default()` expresses the same thing.
- crates/libtransmission/src/api_compat.rs:941-943 — `filter(...).count() as isize != 0` is a direct `std::count` translation; `self.path.back().is_some_and(|k| pool.contains(k))` is the idiomatic form and drops the cast and unwrap.
- crates/libtransmission/src/api_compat.rs:24-33 — `Style` is a `u8` newtype with associated consts split across two `impl` blocks, emulating a C++ `enum class : uint8_t`; a `#[repr(u8)]` enum with explicit discriminants would be simpler unless the transparent `u8` layout is needed for FFI (not visible in this chunk).
- crates/libtransmission/src/api_compat.rs:820,826-832,862-893 — `std::string_view` constants are stored as `&[u8]` byte-string literals; `&str` matches the C++ intent unless `tr_strlower`/`tr_strv_contains` require bytes.

## DRY / YAGNI / KISS
- crates/libtransmission/src/api_compat.rs:964-984 — hand-written `State::new()` plus `impl Default` duplicate what `#[derive(Default)]` provides, since every field and `Style` already implement `Default`.
- crates/libtransmission/src/api_compat.rs:99,948 — `#[repr(C)]` on `ApiKey` and `State` with no FFI use visible in this chunk.
- crates/libtransmission/src/api_compat.rs:322-533,678-816 — `RpcKeys` and `SessionKeys` repeat many identical pairs (e.g. `alt_speed_down` at 325 and 680, `download_dir` at 355 and 705, `rpc_host_whitelist` at 454 and 760); a shared macro or generator could emit both tables from one list.

## COMPLEXITY
- none above threshold; `guess_error_code` (line 847) has about 3 branches in a flat loop.

## REWRITE?
no — the chunk is mostly declarative key tables and one small lookup helper; only idiomatic tidy-ups are needed.
