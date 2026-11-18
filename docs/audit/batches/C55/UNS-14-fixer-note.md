# UNS-14 fixer note (C55, D-6120)

Behaviour unchanged (bytes of .bin, hashes, compare sign, predicates). No regression test needed: existing net/blocklist/web_utils/web tests cover it (57 pass before and after: ci-logs/gr-C55-UNS-14-{before,after}.log).

## Changes
- net.rs: `tr_address` helpers `v4_in_addr`, `v4_octets`, `v6_in6_addr` (the only union reads, 2 unsafe) replace 17 `is_ipv4_*` byte-pointer predicates, 5 `IN6_IS_ADDR_*`, teredo/6to4 u32/u16 pointer reads, `to_compact`, hash, `compare` (memcmp -> ordered slice compare, sign only), `unmap_ipv4`; `tr_address::new` builds the union safely (no `zeroed`).
- blocklist.rs: `encode_address` uses the helpers; new `decode_address` (explicit 40-byte record decoder, no raw slice over a struct); CIDR path uses `to_be`/`from_be` instead of htonl/ntohl.
- web_utils.rs: `tr_addressIsIP(Option<&CStr>)` (no callers outside the file).
- tests: web_utils_test: 53 unsafe derefs replaced by safe `tr_url_parsed_t::*_bytes()` accessors; `tr_rand_buffer_slice`; `tr_urlParse(&buf)`; web_test `runWithinBudget` shares the counter by `Arc` (no AssertSend / raw pointer).

## Unsafe (scripts/count-unsafe.sh)
net.rs 88 -> 58; blocklist.rs 6 -> 0; web_utils.rs 5 -> 4; tests/web_utils_test.rs 54 -> 0 (part 2: the `view_field` helper is gone; 53 call sites use safe accessors `scheme_bytes()`/`host_bytes()`/`sitename_bytes()`/`path_bytes()`/`query_bytes()`/`fragment_bytes()` on `tr_url_parsed_t`, borrowed for the parsed value's lifetime; web_utils.rs unchanged at 4 unsafe, accessors call the existing safe `view`); tests/web_test.rs 2 -> 0; TOTAL 3331 -> 3238.

## DEFERRED
- web_utils.rs:78-99 `tr_url_parsed_t<'a>`/`view`: callers announcer.rs:1145,1380, announce_list.rs:108,634,671 store it without a lifetime.
- web_utils.rs:135,185 `unsafe fn tr_urlPercentEncode*` (OutputIt contract): callers show.rs:662, announcer_http.rs:1452,1458, webseed.rs:1181, magnet_metainfo.rs:458-480.
- web_utils `tr_webGetResponseStr -> &'static CStr`: lives in web.rs (not on list).
- net.rs sockaddr casts (from_sockaddr 1002-1026, 2192-2203, 2607-2673) and socket FFI: stay (FFI).
- ip_cache.rs, tests/ip_cache_test.rs, session.rs ip_cache_ sites: held by track B / others.
- tests/blocklist_test.rs (23 unsafe): all go through raw `session_`; needs safe `SessionTest::session()` in test_fixtures.rs (not on list).
