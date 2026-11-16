# crates/libtransmission/src/tests/announcer_udp_test.rs lines 1187-2368
lines: 1182 | unsafe: 21

## BUG?
- crates/libtransmission/src/tests/announcer_udp_test.rs:1730,1750,1933,1953,2138,2158,2322,2342 — `connection_ids[ipp]` and `expected_responses[ipp]` index with a value derived from `sa_family`, so any family other than AF_INET/AF_INET6 panics on an out-of-range index instead of failing the assertion cleanly.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1284,1286,1288,1439,1441,1443,1605-1612,1831-1833,2036-2038 — `tr_address::from_string(...).unwrap_or_default()` silently turns a malformed literal into the default address, hiding a typo in the fixture (C++ `value_or(tr_address{})` does the same, so this is a faithful but lossy translation).
- crates/libtransmission/src/tests/announcer_udp_test.rs:1393,1548,1766,1970,2175 — `expected_response.interval as u32` narrows an `i64` without a check; harmless for the 3600 constant but a silent truncation if the constant ever changes.

## UNSAFE
- crates/libtransmission/src/tests/announcer_udp_test.rs:1218,1366,1521,1713,1916,2121,2305 — FFI-required — all-zero initialization of the C struct `libc::sockaddr_storage`, which has no safe zero constructor and for which all-zero is a valid bit pattern.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1406,1561,1782,1791,1983,2188 — removable-with-refactor (add a safe byte-view accessor on `tr_address`, e.g. returning the 4- or 16-byte address, so the test stops reading union members) — each reads an `in_addr`/`in6_addr` union member inside a SAFETY comment.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1730,1750,1933,1953,2138,2158,2322,2342 — removable-trivially — `(*from_ptr).sa_family` is a raw dereference of a pointer that aliases the owned local `from`; reading `from.ss_family` (same leading family field) needs no unsafe.

## RUSTIFY
- crates/libtransmission/src/tests/announcer_udp_test.rs:1407,1562,1783,1792,1984,2189 — `buf.add(ptr as *const c_void, size)` takes a raw pointer plus length; a slice-taking form (e.g. `buf.add(&s_addr.to_ne_bytes())`) removes the cast and the manual size.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1243,1259,1416,1571 — `buf.to_buf(arr.as_mut_ptr() as *mut c_void, size)` copies into a fixed `[u8; 256]` via raw pointer; a slice-returning accessor would remove the copy.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1723,1739,1926,1942,2131,2147,2315,2331 — manual `let mut i: u8 = 0; while i < N { ...; i += 1; }` index loops; `for i in 0..N` expresses the same thing.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1679,1689,1778,1962,2006,2167,2211 — address family is an integer-as-enum (`TR_AF_INET.0 as usize`, `TR_AF_INET6.0 as usize`) used for indexing and comparison; an enum or typed index would remove the `.0 as usize` casts.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1212,1360,1515,1704,1907,2112,2296 — the C++ callback out-parameter is emulated with `Rc<RefCell<Option<T>>>` captured by a boxed `FnMut`; returning the response from the call would remove the shared cell if the announcer API allows it.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1644,1720,1923,2128,2312 — fixed-size `std::array` from C++ is translated as `Vec` (`vec![0; ...]`, `.map().collect()`); `[T; N]` fits since N is a compile-time constant.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1284,1383,1423 — generated overload suffixes (`new__2`, `new__3`, `expectEqual__3`, `expectEqual__4`) hide which overload is called; descriptive names would read better.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/announcer_udp_test.rs:1292-1317,1447-1472,1616-1641,1837-1861,2042-2066,2230-2254 — the `tr_announce_request` setup (event, port, key, numwant, up, down, corrupt, leftUntilComplete, tracker_id, peer_id, info_hash) is copied six times and differs only in `announce_url`; a `make_announce_request(url)` helper would cover all of them.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1319-1347,1474-1503,1863-1896,2068-2101,2256-2285 — the `expected_response` boilerplate (info_hash, did_connect, did_timeout, min_interval, downloads, errmsg, warning, tracker_id, external_ip) is repeated five times with only pex/seeders varying.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1216-1222,1364-1370,1519-1525,1711-1717,1914-1920,2119-2125,2303-2309 — the `sockaddr_storage` / `from_ptr` / `fromlen` setup is repeated seven times and could be one helper.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1723-1735,1922-1938,2127-2143,2311-2327 — the identical connection-handshake loop is repeated four times across the dual-stack tests.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1730,1750,1933,1953,2138,2158,2322,2342 — the expression `tr_af_to_ip_protocol(unsafe { (*from_ptr).sa_family } as i32).0 as usize` with the same SAFETY comment appears eight times and should be one helper.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1276-1280,1430-1434,1586-1590,1820-1824,2025-2029 — the `Interval`, `Leechers`, `Seeders` constants are redeclared in five tests; hoist them to module scope.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1281-1290,1436-1445,1603-1614,1830-1834,2035-2039 — the three-address fixtures are rebuilt from the same string literals in every test with the same 3-line `tr_socket_address::new__2(...)` pattern; one fixture helper would serve all of them.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1386-1416,1541-1571,1963-1992,2168-2197 — the announce-response buffer building (action, transaction id, interval, leechers, seeders, address loop) is duplicated four times.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1241-1243,1257-1259,1415-1416,1570-1571 — messages are copied into `arr` before `handle_message`, while 1802, 1992 and 2197 pass `buf.data()` directly; use one form throughout.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1701,1904,2109,2293 — `upkeep_timer` is bound to a non-underscore name and never read, while 1207, 1356 and 1511 use `_upkeep_timer` for the same purpose.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1214,1362,1517 versus 1706-1709,1910-1912,2114-2117,2298-2301 — two different callback-capture styles are used for the same announce-callback job.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1338,1494 versus 1680-1692,1883-1885 — `addresses[i]` is passed by value in some `tr_pex::new__2` calls and `.clone()` in others.
- none — no function definitions in this range, so no TEST-ONLY tags apply here.

## COMPLEXITY
- crates/libtransmission/src/tests/announcer_udp_test.rs:1584 (canAnnounceDualStack) — about 7 branches (for, two while, for, if/else, one if), nesting depth 3, roughly 130 lines.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1818 (announceDualStackOnlyIPv4Successful) — about 8 branches (two while, for, if/else, ternary, if), nesting depth 3, roughly 200 lines.
- crates/libtransmission/src/tests/announcer_udp_test.rs:2023 (announceDualStackOnlyIPv6Successful) — about 8 branches (two while, for, if/else, ternary, if), nesting depth 3, roughly 200 lines.
- crates/libtransmission/src/tests/announcer_udp_test.rs:2228 (announceDualStackNoneSuccessful) — about 5 branches (two while, `&&`, if), nesting depth 2, roughly 140 lines.

## REWRITE?
no — these are faithful translations of the C++ tests; the duplication and casts are best removed with shared helpers and a few safe accessors, not a rewrite.
