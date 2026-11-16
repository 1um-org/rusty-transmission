# crates/libtransmission/src/serializer.rs [lines 955-1914]
lines: 960 | unsafe: 1

## BUG?
- crates/libtransmission/src/serializer.rs:1442 — `val.unwrap() as u8` wraps out-of-range integers before matching (256 matches `off`, 257 matches `fast`); upstream's `static_cast` to `uint8_t` wraps the same way, but no range check exists.
- crates/libtransmission/src/serializer.rs:1368 — `val.unwrap() as u16` silently truncates the port (65537 becomes port 1) with no range check; upstream `from_host(uint16_t)` narrows the same way.
- crates/libtransmission/src/serializer.rs:1634 — negative `i64` is cast with `as usize` and accepted as a huge `size_t`; upstream `static_cast<size_t>` does the same, so this is a missing sign check.
- crates/libtransmission/src/serializer.rs:1662 — negative `i64` is cast with `as u64` and accepted as a huge `uint64_t`; same missing sign check as line 1634.
- crates/libtransmission/src/serializer.rs:1736 — `val.unwrap() as i32` truncates a 64-bit diffserv value to `int` with no range check; mirrors upstream `static_cast<int>`.
- crates/libtransmission/src/serializer.rs:1311 — `val.unwrap() as tr_mode_t` truncates a 64-bit mode to the mode width with no range check; mirrors upstream `static_cast<tr_mode_t>`.

## UNSAFE
- crates/libtransmission/src/serializer.rs:1442 — removable-trivially — `tr_open_files__Preallocation` is a plain `pub struct (pub u8)` (open_files.rs:60), so a direct construction `tr_open_files__Preallocation(val as u8)` replaces the transmute; the SAFETY comment at 1441 is also inaccurate, since upstream `static_cast` on a `uint8_t` enum needs no validity assumption.

## RUSTIFY
- crates/libtransmission/src/serializer.rs:1033,1061,1089,1128,1227,1291,1335,1363,1406,1483,1629,1657,1685,1713,1768 — `to_*` converters write through `&mut` out-params and return `bool`; returning `Option<T>` (or `Result`) is the idiomatic form.
- crates/libtransmission/src/serializer.rs:1036-1042,1064-1070,1092-1098,1134-1153,1157-1173,1233-1252,1256-1272,1294-1305,1309-1315 — transpiled `{ let val = ...; if val.is_some() { ... val.unwrap() } }` scaffolding with doubled closing braces; `if let Some(v) = ...` removes the double check and the unwraps.
- crates/libtransmission/src/serializer.rs:1524-1525,1545,1567 — `TR_NUM_PREFERRED_TRANSPORT` is used as an "invalid" sentinel returned from `LoadSingle` and tested with `>=`; `Option<tr_preferred_transport>` expresses this directly.
- crates/libtransmission/src/serializer.rs:1542-1553 — manual `while i < n` index loop over `l.unwrap()[i]` with a manual `i` counter; `iter().take(n)` with a `for` loop is the idiomatic form, which also makes the `i.wrapping_add(1)` at 1553 unnecessary.
- crates/libtransmission/src/serializer.rs:1036,1064,1338 — `let mut val` is never mutated.
- crates/libtransmission/src/serializer.rs:1140,1160,1239,1259,1418,1438,1498,1780,1800,1825 — every linear table scan is an open-coded `for (k, v) in Keys.iter() { if ... { return } }` loop; a single `iter().find(...)` helper would replace all of them.
- crates/libtransmission/src/serializer.rs:1847-1853,1848 — a `static once: Once` global guards registration inside `ensure_default_converters`; this could be a `LazyLock`/`OnceLock` value or registration at construction.

## DRY / YAGNI / KISS
- crates/libtransmission/src/serializer.rs:1033-1046,1061-1074,1089-1102,1629-1643,1657-1671,1685-1699,1335-1349 — `to_bool`, `to_double`, `to_int64`, `to_size_t`, `to_uint64`, `to_string`, `to_msec` have the same "`value_if::<T>()` then assign" body; one generic helper would replace all seven.
- crates/libtransmission/src/serializer.rs:1134-1153,1233-1252,1412-1431,1492-1509,1772-1793 — the `strlower(strip(val))` plus linear key scan is repeated across `to_encryption_mode`, `to_log_level`, `to_preallocation_mode`, `LoadSingle`, and `to_verify_added_mode`.
- crates/libtransmission/src/serializer.rs:1157-1173,1254-1272,1433-1452,1795-1813 — the integer-to-enum reverse lookup blocks in four converters follow the same pattern and could share one helper.
- crates/libtransmission/src/serializer.rs:1200,1283,1463,1837 — `from_*` for enums repeats `new__2(val.0 as i64)` and the reverse table lookups at 1188-1195,1592-1599,1825-1832 are the same pattern again.
- crates/libtransmission/src/serializer.rs:1051-1055,1079-1083,1107-1111,1647-1651,1675-1679,1353-1357,1703-1707 — pure pass-through `from_*` wrappers (`new__2(*val)`) that differ only by type; a generic conversion would remove them.
- crates/libtransmission/src/serializer.rs:1890-1903 — fourteen empty `impl Converters__Dispatch for X {}` marker impls; a single blanket or macro-generated impl would be simpler.
- none for TEST-ONLY: every function in this range is reachable from production `ensure_default_converters` (1846-1887) or the `tr_variant__Val` impl (1907-1911).

## COMPLEXITY
- crates/libtransmission/src/serializer.rs:1483 `to_preferred_transport` — about 8 branches; a closure (`LoadSingle` at 1486-1527) with 4-5 nested branches, plus a manual loop at 1542-1553 with an inner `if`.
- crates/libtransmission/src/serializer.rs:1128 `to_encryption_mode` — about 7 branches, nesting depth 4 (if-let, for, if-eq, repeated for the integer path).
- crates/libtransmission/src/serializer.rs:1406 `to_preallocation_mode` — about 7 branches, nesting depth 4 (if-let, for, if-eq, plus the unsafe integer path at 1433-1452).
- crates/libtransmission/src/serializer.rs:1227 `to_log_level` — about 7 branches, nesting depth 4.
- crates/libtransmission/src/serializer.rs:1768 `to_verify_added_mode` — about 6 branches, nesting depth 4.
- crates/libtransmission/src/serializer.rs:1713 `to_diffserv_t` — about 5 branches, nesting depth 3.

## REWRITE?
yes — the transliteration is mechanical throughout (doubled `{ }` scaffolding, `is_some`/`unwrap` pairs, bool-returning out-params, sentinel values), and a generic Option-returning lookup and conversion helper would shrink this range substantially. The `Converters` registration interface constrains signatures, so the change needs the registration API to move too.
