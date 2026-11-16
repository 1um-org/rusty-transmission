# crates/utils/src/remote.rs lines 2761-4185
lines: 1425 | unsafe: 1

## BUG?
- crates/utils/src/remote.rs:3980 — `arg` takes everything after `pos + 2`, but upstream `arg = &config.filter[pos + 2]` builds a `string_view` from a `char const*`, which stops at the first NUL, so a filter containing an embedded NUL is matched differently (edge case, low impact).
- crates/utils/src/remote.rs:4111-4112 — the `assert!`s panic on an empty or non-numeric `r:` filter value (and on ERANGE) where upstream `std::stof` throws, so malformed user input reaches a panic instead of an error return.

## UNSAFE
- crates/utils/src/remote.rs:4109 — removable-with-refactor (hand-written prefix float parser mirroring `strtof`: leading whitespace, sign, digits, fraction, exponent; drops the errno and `stof_end` checks at 4107-4112) — the `libc::strtof` call only emulates `std::stof` and is not required at an FFI boundary.

## RUSTIFY
- crates/utils/src/remote.rs:2815-2820,2898-2903 — `if x.is_none() { return; } let x = x.unwrap();` should be `let Some(torrents) = ... else { return };`.
- crates/utils/src/remote.rs:2880-2882 — `let mut is_open` followed by `is_some()`/`unwrap()` should be `if let Some(is_open) = ...`; the `mut` is unneeded.
- crates/utils/src/remote.rs:2777-2785 — manual `bit` counter inside a `while` with `piece` bumped by hand; a bounded `for` over the eight bits with an explicit `piece == piece_count` break is clearer.
- crates/utils/src/remote.rs:2824-2871 — index-driven `while it != end` loop with a `'cont:` labeled block and `it.wrapping_add(1) < end` should be `for (i, t_var) in torrents.iter().enumerate()` with `continue`.
- crates/utils/src/remote.rs:3359-3394 — same index loop and `'cont:` block as in `print_trackers`; `enumerate` with `i + 1 < len` replaces the manual counter.
- crates/utils/src/remote.rs:2939-2940 — `t.is_some() && t.unwrap()...` should be `if let Some(t) = ...` with the id check as a `filter`.
- crates/utils/src/remote.rs:2993-3020 — ten `value_if` results are checked by a nine-term `||` chain and then unwrapped one by one; a single let-else over the tuple (or per-field let-else) removes both lists.
- crates/utils/src/remote.rs:3159-3163 — 24 `Option`s are packed into a tuple, destructured, and rebuilt only to test for `None`; a let-else ladder or a struct built once is clearer.
- crates/utils/src/remote.rs:3576-3577 — the 16-term `is_some()` chain followed by a 16-value tuple `unwrap` is the same pattern; one let-else replaces both.
- crates/utils/src/remote.rs:3224-3266 — `match` arms use bare integers `0`..`3` with `/* TR_TRACKER_* */` comments, duplicating the constant values so a renumbered constant would silently mismatch; match on the typed constants.
- crates/utils/src/remote.rs:3966-3982 — `pos` index arithmetic with `wrapping_add` and `get()` is a `strip_prefix(b"~")` plus a `strip_prefix` of the `x:` form.
- crates/utils/src/remote.rs:4031 — `shim::sv_find(...) != usize::MAX` uses the npos sentinel to express "contains"; a bool contains-check reads directly (same at 4043 and 4086).
- crates/utils/src/remote.rs:4172-4181 — each id allocates two temporary Vecs through `concat()`, and the empty case reassigns `*res`; `extend_from_slice` plus `push(b',')`, and `if res.is_empty() { res.push(b',') }`, do the same with no temporaries.

## DRY / YAGNI / KISS
- crates/utils/src/remote.rs:3472,3481,3490,3499,3508,3535,3790,3799 — eight copies of `if b { &b"Yes"[..] } else { &b"No"[..] }` inside `shim::B(...)`; one `yes_no(b: bool)` helper replaces them.
- crates/utils/src/remote.rs:3600-3623,3641-3664 — the effective up/down limit selection (alt limit, then regular limit, then "Unlimited") is written out twice line for line; one helper taking the four values covers both.
- crates/utils/src/remote.rs:3633-3639,3674-3680 — the "Upload speed limit" and "Download speed limit" `bprint!` calls differ only in field names; one helper formats both.
- crates/utils/src/remote.rs:3700-3767 — eight identical `if (alt_day & TR_SCHED_X) != 0 { bprint!("X ") }` blocks; a table of `(mask, name)` with one loop replaces them.
- crates/utils/src/remote.rs:3192-3218,3272-3297 — the announce and scrape status blocks have the same shape (last-result timestamp, succeeded / timed-out / error) and differ only in field names and labels; one helper parameterized on those covers both.
- crates/utils/src/remote.rs:3225-3266,3305-3337 — the two `switch` blocks over the same four tracker states (INACTIVE, WAITING, QUEUED, ACTIVE) repeat the same structure with different text; one helper taking the state and label replaces both.
- crates/utils/src/remote.rs:3811-3835,3844-3873 — the "CURRENT SESSION" and "TOTAL" blocks print the same Uploaded / Downloaded / Ratio / Duration lines; one helper covers both.
- crates/utils/src/remote.rs:3159 — `download_count` is checked in the guard but never printed; upstream does the same (`upstream/utils/remote.cc:1688`), so this is a faithful carry-over, noted only so it is not mistaken for dead code.

## COMPLEXITY
- crates/utils/src/remote.rs:3400 `print_session` — about 50 branches (14 `if let` fields, the 16-term `&&` chain at 3576, the alt-speed and seven weekday checks), nesting depth 4 (3576 → 3684 → 3702).
- crates/utils/src/remote.rs:3945 `filter_ids` — about 30 branches across an 8-arm `match` and the `for` / `if let` / `for label` nest at 4053-4068, nesting depth 5.
- crates/utils/src/remote.rs:2893 `print_torrent_list` — about 20 branches (nine-term `||` guard at 2996-3005, two ternaries, the sort closure), nesting depth 4.
- crates/utils/src/remote.rs:3090 `print_trackers_impl` — about 25 branches (24-field guard at 3159, announce and scrape if/else ladders at 3189-3300, two 4-arm `match`es), nesting depth 4.

## REWRITE?
yes — this range is a mechanical C++ transliteration: `Option`s are checked then unwrapped throughout, index `while` loops carry labeled blocks, and the print blocks are repeated. Let-else, a `yes_no` helper and a table-driven day list would shrink it substantially with the same output.
