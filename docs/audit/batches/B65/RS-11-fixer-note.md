# B65 RS-11 fixer note (net-web leftovers: web_utils, blocklist, mime_types, ip_cache)

Done
- blocklist.rs: `warn_io(read, path, error, code)` replaces six copies of the "Couldn't read/save '{path}': {error} ({error_code})" block (texts byte-identical, two literals kept for translation); `binFile()` returns `&[u8]`; debug ordering assert uses `windows(2)`; `#[repr(C)]` dropped on two Rust-only structs.
- web_utils.rs: `Schemes.contains(..)` for the tracker/url scheme checks, `is_some_and` replaces `is_some()+unwrap()` pairs; `#[repr(C)]` dropped on `tr_url_parsed_t`.
- mime_types.rs: `#[repr(C)]` dropped on `mime_type_suffix`.

Skipped (reason)
- `tr_urlParse` split, `split_once`, `ensureLoaded` split, `parse_addr` helper, `find_map` parsers, `sort_unstable_by_key` (needs `tr_address: Ord`; owned by net.rs), `&'static str` mime table / slice (field type change; hand-counted array lives between `//|` lines), `psl_builtin_ctx` (call sites sit inside `//|`-paired code): each would reorder or merge `//|` lines of a 1:1 module.
- ip_cache.rs: `impl` merge / accessor merge / `is_updating_t` enum: would reorder `//|` lines. `#[repr(C)]` already absent.
- Test tables (web_utils_test parts, ip_cache mediators, blocklist asserts, path helper): the test files are 1:1 with `//|` lines interleaved; a table would reorder them. net_test predicate table: deferred to track C.

Unsafe: web_utils 4 -> 4, ip_cache 5 -> 5, blocklist 0, mime_types 0; none removed, none moved.

Tests (container, workspace): cargo check --workspace --all-targets ok; clippy -D warnings ok; fmt ok; lib tests web_utils 6, blocklist 11, ip_cache 6, mime 6 passed. `//|`/`//@` diff check empty. No DEV rows needed.

Fix round 1 (review rs11-rs10-review1)
- FIX done: `warn_io` is now `macro_rules! warn_io!` (defined after `use crate::*;`), so each of the six warnings logs its own source line again.
- MORE done: five `is_some()/unwrap()/else return None` blocks in the parse* functions are `?` (is_ipv4 test kept in parseCidrLine); `parseLine` uses `if let Some(range)`; web_utils `&remain[..=pos]` / `&remain[pos + 1..]`; `reserve(count + 1)` without the isize cast.
- Unsafe: unchanged (web_utils 4 -> 4, ip_cache 5 -> 5, blocklist 0); none removed, none moved. No DEV row. Tests: web_utils 6, blocklist 11, ip_cache 6 passed; check, clippy -D warnings, fmt ok; `//|`/`//@` diff empty.
