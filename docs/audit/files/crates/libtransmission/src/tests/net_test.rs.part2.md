# crates/libtransmission/src/tests/net_test.rs lines 939-1925
lines: 987 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/net_test.rs:1835,1848,1855,1857,1859,1861,1863,1865 — `res: i32` encodes ordering as a -1/0/1 sentinel; `std::cmp::Ordering` would express the expected result without sign tricks.
- crates/libtransmission/src/tests/net_test.rs:986,1038,1090,1142,1194,1246,1298,1372,1446,1520,1594,1668,1742,1816 — `ASSERT_TRUE!(address.is_some())` followed by `address.as_ref().unwrap()`; binding with `.expect(...)` or a helper that returns the parsed address removes the double-unwrap (the assert does return early, so this is safe, just clumsy).
- crates/libtransmission/src/tests/net_test.rs:1921 — `display_name__2()` is an overload-suffix name for the Rust port of the C++ overloaded `display_name` (see crates/libtransmission/src/net.rs:901 and :2270); a more descriptive name would help, but renaming is out of scope for this audit.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/net_test.rs:955-976,1007-1028,1059-1080,1111-1132,1163-1184,1215-1236,1267-1288 — the same 20-row address list (about 13 rows identical in every test) is copied into seven IPv4 predicate tests and only the expected-bool column differs; one shared address table with per-predicate expectations would remove roughly 140 lines.
- crates/libtransmission/src/tests/net_test.rs:1335-1362,1409-1436,1483-1510,1557-1584,1631-1658,1705-1732,1779-1806 — the same 26-row IPv6 address list is copied into seven IPv6 predicate tests with only the expected column changing.
- crates/libtransmission/src/tests/net_test.rs:980-988,1032-1040,1084-1092,1136-1144,1188-1196,1240-1248,1292-1300,1366-1374,1440-1448,1514-1522,1588-1596,1662-1670,1736-1744,1810-1818 — the identical parse/assert/loop body is repeated in 14 tests; a shared `check_predicate(cases, |a| a.is_ipv4_benchmark())` helper would collapse them.
- crates/libtransmission/src/tests/net_test.rs:1855-1865 — six near-identical EXPECT_EQ lines per pair; a loop or helper over the ordering operators would be tighter.

## COMPLEXITY
- none

## REWRITE?
no — this is a mechanical table-driven test file; the duplication is fixed by a shared table and a helper, not by restructuring the tests.
