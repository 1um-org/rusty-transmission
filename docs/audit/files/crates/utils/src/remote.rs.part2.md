# crates/utils/src/remote.rs lines 1374-2760
lines: 1387 | unsafe: 8

## BUG?
- crates/utils/src/remote.rs:1983,2006 — `i + j` and `j + i - k` add server-supplied i64 values unchecked, so they panic on overflow in debug builds and wrap silently in release (upstream `*i + *j` is signed-overflow UB).
- crates/utils/src/remote.rs:2476 — `(i + 1) & 0b11` overflows at `i == i64::MAX` with the same debug-panic / release-wrap split, inherited from upstream `(*i + 1) & 0b11`.
- crates/utils/src/remote.rs:2565,2567 — `priorities[i]` and `wanteds[i]` are unchecked, so a server response whose `priorities` or `wanted` vector is shorter than `files` panics here (upstream `->at(i)` throws, so it also fails, but the Rust side has no guard).
- crates/utils/src/remote.rs:1697,1711 — `{:.0}` renders NaN as "NaN", where upstream `fmt::format("{:.0f}")` renders "nan", a cosmetic divergence when `recheck_progress` is NaN.

## UNSAFE
- crates/utils/src/remote.rs:1534,1605 — FFI-required — libcurl callback ABI (`unsafe extern "C" fn`) that must take raw `*mut c_void` user data and buffer pointers.
- crates/utils/src/remote.rs:1539,1615 — FFI-required — dereferences the libcurl user-data pointer into `&mut` (`Vec<u8>` / `RemoteConfig`); sound only while no other borrow of that object is live during `curl_easy_perform`.
- crates/utils/src/remote.rs:1541,1619 — FFI-required — builds a slice from libcurl's raw `ptr` for `size * nmemb` bytes; the shim's zero-length early return makes a null `ptr` with length 0 safe.
- crates/utils/src/remote.rs:1791,1794 — removable-with-refactor (format into a safe `&mut [u8]` writer that truncates and returns the written length, so no raw `begin`/`end` pointers or `offset_from` are needed) — the unsafety exists only because `shim::format_to_n` takes a raw pointer.

## RUSTIFY
- crates/utils/src/remote.rs:1659-1664,2495-2500,2508-2514,2526-2532,2708-2713,2726-2731 — `is_none()` checks followed by `unwrap()` should be `let Some(x) = ... else { ... }`, which `print_details` already uses at 1805 and 1818, so the style is inconsistent within the chunk.
- crates/utils/src/remote.rs:1876-1887,2546-2623,2715-2753 — manual index / `while` loops with `wrapping_add` and `'cont:` labeled blocks stand in for `for (i, x) in ….iter().enumerate()` and `continue`; the `begin` variable at 1876 is always 0.
- crates/utils/src/remote.rs:2667-2675 — a long `a.is_some() && b.is_some() && …` guard followed by six `unwrap()` calls is expressed directly as `if let (Some(a), Some(b), …) = (…)`.
- crates/utils/src/remote.rs:2075,2084,2093,2365,2374,2388,2413,2422,2436 — `match` over i64 with literal arms and `/* TR_… */` comments instead of the named constants or a typed enum, a drift risk if the constants change.
- crates/utils/src/remote.rs:1786-1794 — `format_date` threads a raw `*mut u8` cursor and computes its length with `offset_from`; a slice-returning formatter avoids the pointer arithmetic.
- crates/utils/src/remote.rs:2583-2601 — the `Pristr` closure matches an i64 priority against `TR_PRI_*` values cast with `as i64`, rather than matching the typed priority value.

## DRY / YAGNI / KISS
- crates/utils/src/remote.rs:1833-2468 — 37 copies of `if let Some(x) = t.value_if::<T>(KEY) { bprint!("  Label: {}\n", …) }`; a small per-field helper would collapse them.
- crates/utils/src/remote.rs:2154-2158,2164-2168,2174-2178,2184-2188,2222-2226 — five copies of `let i = …unwrap_or(0); if i != 0 { bprint!(…format_date…) }` differing only in label and key; one helper with those two parameters.
- crates/utils/src/remote.rs:2295-2324,2326-2355 — the download-limit and upload-limit blocks are the same code with different keys and labels; one helper covers both.
- crates/utils/src/remote.rs:1965,1974,2310,2341 — the Speed-to-string formatting is repeated per field; the same helper that folds the limit blocks would absorb it.
- crates/utils/src/remote.rs:1897-1903,2068-2069,2241-2247,2251-2257,2261-2267 — five copies of `unwrap_or(sv!(""))` followed by `if !sv.is_empty()` string printing; one helper.
- crates/utils/src/remote.rs:1930,2235,2458,2617 — four inline `if b { "Yes" } else { "No" }` renderings (2235 inverted); a `yes_no(bool)` helper.
- crates/utils/src/remote.rs:1615,1745,1815,1897,2026,2523,2735 — needless `mut` bindings that are never reassigned.
- crates/utils/src/remote.rs:1800,2490,2703 — `print_details`, `print_file_list` and `print_peers` repeat the same preamble (find `TR_KEY_torrents`, iterate, skip non-map entries); one `for_each_torrent` helper.

## COMPLEXITY
- crates/utils/src/remote.rs:1800 `print_details` — about 690 lines, roughly 75 branch points (if / if-let / else / match arms), nesting up to 4 (for, if-let, while, if-let).
- crates/utils/src/remote.rs:2490 `print_file_list` — roughly 12 branch points, nesting up to 5 (for, block, while, labeled block, if).
- crates/utils/src/remote.rs:1654 `get_status_string` — 7-arm match with nested ifs, roughly 12 branch points, nesting 3.
- crates/utils/src/remote.rs:2703 `print_peers` — roughly 5 branch points, nesting 4; `print_peers_impl` (2633) is low.

## REWRITE?
no — the chunk is a line-by-line port of the upstream print helpers, so the fixes are local (let-else, one field-print helper, a yes/no helper, the overflow checks), not a rewrite.
