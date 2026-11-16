# crates/libtransmission/src/announcer_udp.rs lines 1001-1905
lines: 905 | unsafe: 85

## BUG?
- crates/libtransmission/src/announcer_udp.rs:1044,1049 — fail_all walks the list by index via nth(), so a fail callback that erases an earlier element makes the cursor skip one, whereas upstream's range-for over std::list (deviation announcer_udp.050) does not.
- crates/libtransmission/src/announcer_udp.rs:1059,1064 — same index-cursor skip hazard in the announces loop of fail_all.
- crates/libtransmission/src/announcer_udp.rs:1199,1202 — maybe_send_requests__2 uses an index cursor over the live list while maybe_send_request can run callbacks, so removal of an earlier entry skips the next request.
- crates/libtransmission/src/announcer_udp.rs:1208,1247,1270 — `req`'s payload pointer is taken from inside self's list, then self is used as `&mut` in maybe_send_request, which reads that payload after the mutable reborrow: aliasing hazard.
- crates/libtransmission/src/announcer_udp.rs:1143,1146 — after req.fail() the cursor is re-found by comparing a possibly freed node address; if a re-entrant push reuses that address, the wrong node is erased.
- crates/libtransmission/src/announcer_udp.rs:1585,1590,1592 — after on_response() the req pointer may dangle; the address match at 1590 can erase a different node if the callback removed req and a new node reuses its address.
- crates/libtransmission/src/announcer_udp.rs:1628,1630 — same dangling-address erase as 1590 for the scrapes list.
- crates/libtransmission/src/announcer_udp.rs:1514 — action id is truncated to u8 (matches upstream uint8_t enum), so non-protocol values such as 0x101 alias CONNECT/ANNOUNCE/SCRAPE/ERROR; only the transaction-id match guards it.
- crates/libtransmission/src/announcer_udp.rs:1807 — transmute erases the mediator borrow lifetime, so the stored raw pointer outlives the caller's `&mut` with no enforced bound.

## UNSAFE
- crates/libtransmission/src/announcer_udp.rs:1038,1044,1046,1049,1059,1061,1064,1071,1074 — removable-with-refactor (drain each request list with mem::take into a local queue and fire callbacks on owned items, dropping the `*mut Self` receiver) — the raw receiver exists only because callbacks re-enter the tracker; the refactor must keep upstream's append-during-iteration behavior (deviation announcer_udp.050).
- crates/libtransmission/src/announcer_udp.rs:1085,1092,1097,1106,1109 — removable-with-refactor (same drain-and-callback refactor as fail_all) — the receiver is raw only for the callback re-entry and for the nested list walks.
- crates/libtransmission/src/announcer_udp.rs:1120,1125,1129,1131,1134,1139,1143,1146 — removable-with-refactor (retain-style walk over an owned Vec/VecDeque, or a single &mut self loop that removes expired entries after callbacks) — raw list pointer and address-based cursor repair.
- crates/libtransmission/src/announcer_udp.rs:1167,1172,1180,1183 — removable-with-refactor (plain `&mut self` method once the callback path is queued) — the raw receiver is passed only to the two list walkers.
- crates/libtransmission/src/announcer_udp.rs:1194,1199,1202,1208,1217,1222,1227,1238 — removable-with-refactor (iter_mut with a copied payload, so no pointer into the list outlives the &mut self call) — payload aliasing at 1208 is the actual hazard.
- crates/libtransmission/src/announcer_udp.rs:1291 — removable-with-refactor (store authority as an owned Box<[u8]> or a lifetime-carrying &'a [u8] on tau_tracker instead of a raw *const [u8]) — the raw deref is only needed because the field is a raw pointer.
- crates/libtransmission/src/announcer_udp.rs:1411,1414,1431,1433,1439,1448,1451,1462,1465,1474,1480,1482,1485 — removable-with-refactor (announce/scrape/upkeep as plain `&mut self` methods on tr_announcer_udp_impl; the trait wrappers at 1778-1790 then call them directly) — the `*mut Self` receiver exists only for re-entrancy through tracker callbacks.
- crates/libtransmission/src/announcer_udp.rs:1499,1538,1540,1545,1548,1552,1557,1566,1574,1578,1583,1585,1590,1592,1604,1612,1616,1621,1623,1628,1630 — removable-with-refactor (`&mut self` walk over trackers_ with the callback re-entry queued, leaving unsafe only at the trait boundary) — raw receiver and address-based erase, as in 1120-1146.
- crates/libtransmission/src/announcer_udp.rs:1531,1881 — FFI-required — tr_socket_address::from_sockaddr reads a raw sockaddr supplied by the OS (recv `from`, getaddrinfo `ai_addr`).
- crates/libtransmission/src/announcer_udp.rs:1687 — removable-with-refactor (compare authority as borrowed or owned slices, see 1291) — raw-pointer deref used only for equality.
- crates/libtransmission/src/announcer_udp.rs:1704,1708,1710,1712 — removable-with-refactor (hold the mediator as `&'a mut dyn Mediator` and the URL pieces as `&'a [u8]` on the announcer/tracker, dropping the raw pointers) — raw pointers to the mediator and to interned URL substrings.
- crates/libtransmission/src/announcer_udp.rs:1778,1782,1786,1790 — removable-with-refactor (unsafe wrapper disappears once the inherent announce/scrape/upkeep/handle_message take `&mut self`) — raw `self as *mut` forwarding only.
- crates/libtransmission/src/announcer_udp.rs:1807 — removable-with-refactor (make create generic over the mediator lifetime, or take ownership of the mediator, so the transmute is no longer needed) — the transmute only erases the lifetime of the borrowed mediator.
- crates/libtransmission/src/announcer_udp.rs:1822 — FFI-required — zeroed libc::addrinfo, a C struct with no safe constructor.
- crates/libtransmission/src/announcer_udp.rs:1843 — FFI-required — getaddrinfo call.
- crates/libtransmission/src/announcer_udp.rs:1856 — FFI-required — gai_strerror and C-string conversion.
- crates/libtransmission/src/announcer_udp.rs:1872 — FFI-required — freeaddrinfo in the AddrinfoUniq Drop guard.

## RUSTIFY
- crates/libtransmission/src/announcer_udp.rs:1038,1085,1120,1167,1194,1411,1448,1474,1499 — `*mut Self` receivers and `unsafe fn` signatures are C++ this-pointer style; use `&mut self` methods.
- crates/libtransmission/src/announcer_udp.rs:1044,1059,1123,1125,1197,1199,1480,1536,1538 — manual index while-loops over LinkedList with nth() (O(n^2) per walk); use iter_mut/retain or a Vec.
- crates/libtransmission/src/announcer_udp.rs:1088,1250,1427 — manual index loops over NUM_TR_AF_INET_TYPES; use `for ipp in 0..NUM_TR_AF_INET_TYPES`.
- crates/libtransmission/src/announcer_udp.rs:1146,1238,1592,1630 — split_off/pop_front/append to erase an element is a hand-rolled container edit; use retain or remove-by-cursor.
- crates/libtransmission/src/announcer_udp.rs:1514 — integer-as-enum (tau_action_t(u8) with consts at 144-150); use a Rust enum with TryFrom and an explicit unknown arm.
- crates/libtransmission/src/announcer_udp.rs:1346-1356 — #[repr(C)] struct of raw `*const [u8]` pointers mirrors the C++ layout; owned or borrowed fields would drop the raw pointers.
- crates/libtransmission/src/announcer_udp.rs:1664,1674,1416,1453 — null `*mut tau_tracker` sentinel for "no tracker"; return Option<&mut tau_tracker> or an index.
- crates/libtransmission/src/announcer_udp.rs:1819,1841,1843 — getaddrinfo's int return and null-out-param; return Result with a typed error (log at call site).
- crates/libtransmission/src/announcer_udp.rs:1808 — `return Some(Box::new(...) as Box<dyn ...>)` with explicit `return`; create never returns None, so the Option is a needless wrapper.
- crates/libtransmission/src/announcer_udp.rs:1717 — `b"...".to_vec()` allocates a String for a static log message; pass the byte slice directly.

## DRY / YAGNI / KISS
- crates/libtransmission/src/announcer_udp.rs:1038-1076,1120-1159,1194-1242,1563-1637 — the announces/scrapes list walk (index cursor, nth, call, erase-by-address) is repeated four times; one generic helper over a list-of-requests would replace them.
- crates/libtransmission/src/announcer_udp.rs:1590-1592,1628-1630 — the find-by-address and split_off/pop_front/append erase block is duplicated verbatim for announces and scrapes.
- crates/libtransmission/src/announcer_udp.rs:1146,1238 — the same split_off/pop_front/append erase appears in timeout_requests__2 and maybe_send_requests__2.
- crates/libtransmission/src/announcer_udp.rs:1369-1385 — tau_tracker__Request impl forwards to the inherent methods for both request types; scrape reads `tau_scrape_request::ip_protocol` (1381) while announce reads `self.ip_protocol` (1372), inconsistent.
- crates/libtransmission/src/announcer_udp.rs:1857-1861,1883-1893 — the "Couldn't look up" messages are formatted twice with different argument shapes; a shared helper would remove the duplication.
- crates/libtransmission/src/announcer_udp.rs:1807-1808 — `create` returns Option but always returns Some; YAGNI, return Box<dyn tr_announcer_udp> directly.
- crates/libtransmission/src/announcer_udp.rs:1088-1102 — connecting_at timeout loop could be a single iterator over (ipp, conn_at) pairs.

## COMPLEXITY
- crates/libtransmission/src/announcer_udp.rs:1499 handle_message — about 14 branches, nesting depth 4 (trackers loop, if-let for connect, two if-let/erase blocks).
- crates/libtransmission/src/announcer_udp.rs:1247 maybe_send_request — about 5 branches, nesting depth 3.
- crates/libtransmission/src/announcer_udp.rs:1194 maybe_send_requests__2 — about 6 branches (while, compound `||` condition, continue paths, erase), nesting depth 3.
- crates/libtransmission/src/announcer_udp.rs:1120 timeout_requests__2 — about 5 branches, nesting depth 3 (while, if-expired, if-let, else).
- crates/libtransmission/src/announcer_udp.rs:1038 fail_all — about 3 branches across two while loops, nesting depth 2.
- crates/libtransmission/src/announcer_udp.rs:1664 get_tracker_from_url — about 4 branches (parse-failure, for loop with match, creation path).
- crates/libtransmission/src/announcer_udp.rs:1819 tr_announcer_udp__Mediator__dns_lookup — about 5 branches (getaddrinfo rc, NULL/mapped address check, log paths), nesting depth 2.

## REWRITE?
yes — the `*mut Self` re-entrancy design with index cursors over LinkedList and address-based erase is the main source of the aliasing and dangling-pointer hazards; a `&mut self` tracker that queues callbacks would remove most of the unsafe and the repeated walks, while the DNS lookup and FFI wrappers can stay.
