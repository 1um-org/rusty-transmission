# VR1: verification of RFA (clients.rs, torrent_files.rs, web_utils.rs, net.rs)

Verifier VR1 (haiku/low) at HEAD 8326ccc. Its harness forbade writing the report file, so the COORD stored its final reply here (content unchanged, condensed formatting).

## Verdicts
- clients.rs: **sign-off** (0 findings)
- torrent_files.rs: **reject** (1 rule-violation)
- web_utils.rs: **sign-off** (0 findings)
- net.rs: **reject** (2 rule-violations)
Totals: wrong-behaviour 0, rule-violation 3, cosmetic 0.

## Remaining findings
1. torrent_files.rs:1017-1021 — 1.3 item 2 / R4.15 — in-place `std::transform(begin(in_upper), end(in_upper), begin(in_upper), toupper)` is an untagged index loop, not `shim::transform`. Behaviour equivalent. rule-violation (not raised by R03).
2. net.rs:1166-1171 — §8 — IPv6 hash arm (DefaultHasher over addr6 bytes) has DEV net.023 but no `// [deviation: net.023]` tag. rule-violation.
3. net.rs:2170-2172 (tr_port::from_compact), 2289-2291 (from_compact_ipv4), 2312-2314 (from_compact_ipv6) — 1.3 item 2 — `std::copy_n` translated as `ptr::copy_nonoverlapping`, not `shim::copy_n`. Behaviour identical. rule-violation (not raised by R09).

## Accepted (not findings)
R01 F-04/F-05 (multi-line table statements: §1.1, §1.2.5); R03 F6, R06 F-3, R06 F-5, R08 #6, R09 #4, R09 #5 per D-057.

## Verified fixed
- clients.rs: 19 `B(&id[..])` byte-wraps and `{:c}` byte-exact; no `as char`; `char*` buffers `c_char` (item 8); DEV clients.011-013 tagged; CORRECTION clients.001/005; Compare derives Debug.
- torrent_files.rs: F1 gap tag, F2 `-> &[u8]`, F3/F4 move closures, item 2 transform (181, 1177), DEV .005/.006 present.
- web_utils.rs: F-1 generic `BackInsertIter: shim::OutputIt<u8>` (RFB), magnet_metainfo callers use `shim::back_inserter`; web_utils.005 WITHDRAWN; CORRECTIONs present; F-4 SAFETY text fixed.
- net.rs: to_compact_* use `shim::copy_n`; std::hash form with glue `impl Hash`; R09 #1 `!self.port_.empty()`; R09 #2 `from_sockaddr(Option<&sockaddr>)`; R09 #3; item 19 ifaddrs Drop guard.

## Other checks
1.3 items 1, 3, 4, 19 applied; `unimplemented!/todo!/panic!` = 0 in the four files; 183 `unsafe`, each with SAFETY directly above; all DEV ids tagged except net.023. Spot-checks against upstream: buf_append, two_major_two_minor_formatter, tr_clientForId tail; primary_mime_type, sorted_by_path; tr_urlPercentEncode, tr_urlTrackerLogName, isAsciiNonUpperCase; to_compact_ipv4, is_valid_for_peers, to_interface_index.
