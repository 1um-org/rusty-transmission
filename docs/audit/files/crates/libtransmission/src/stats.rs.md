# crates/libtransmission/src/stats.rs
lines: 416 | unsafe: 0

## BUG?
- crates/libtransmission/src/stats.rs:385 — `(shim::time_now() - self.start_time_) as u64` converts a signed difference to unsigned, so a backwards clock step yields a huge `secondsActive`; C++ line 384 converts the same way, so this is inherited rather than introduced by the port.
- crates/libtransmission/src/stats.rs:302-306 — an unparsable stats.json/stats.benc is treated as no history (zeroed stats), so the next `save()` at 326-337 overwrites the file and the prior cumulative totals are lost; C++ `if (!var) return {};` does the same, so this is inherited.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/stats.rs:221,229,237,245,253 — the five marker structs and their `Field__MemberPtr` impls emulate C++ pointer-to-member template arguments (`&tr_session_stats::downloadedBytes`); plain accessor functions, or a table of `(key, fn(&tr_session_stats) -> &u64)`, replace all of it, including the heterogeneous `Fields` tuple at line 268.
- crates/libtransmission/src/stats.rs:166-173 — `config_dir_: Vec<u8>` with manual `/stats.json` and `/stats.benc` concatenation through `tr_pathbuf` (lines 287, 294, 337); a `PathBuf` field with `join` is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/stats.rs:304,311,399 — the zero literal `tr_session_stats { ratio: 0.0, uploadedBytes: 0, ... }` is written three times; a `Default` impl removes the copies (the `Zero` const at line 154 uses `TR_RATIO_NA` and must stay distinct).
- crates/libtransmission/src/stats.rs:387,411 — the `tr_getRatio(...) as f32` expression is written twice; a helper removes the duplicate.
- crates/libtransmission/src/stats.rs:166 — `#[repr(C)]` on `tr_stats` (which holds a `Vec<u8>`) has no C-side consumer in the crate; the struct is embedded by value at session.rs:3665, so the attribute looks unneeded (verify no FFI consumer before removing).
- crates/libtransmission/src/stats.rs:287-298 — KISS: the stats.json/stats.benc fallback is two nested if/else chains with a `} } }` brace pattern; a single loop over `[("stats.json", json), ("stats.benc", benc)]` taking the first existing file expresses the same logic.

## COMPLEXITY
- crates/libtransmission/src/stats.rs:281 — `load_old_stats`, roughly 4 branches (json exists, benc exists, parse result none, unwrap), nesting depth 3 through the brace-wrapped else-if chain.

## REWRITE?
no — this is a faithful small port; the only heavy part is the serializer marker scaffolding (lines 219-274), which is a separate refactor of serializer.rs.
