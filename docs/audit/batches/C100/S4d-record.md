# RW-31f S4d record, part 1: getaddrinfo (worker 104-S4d, COORD 104)

Branch C100-S4d on ff162a2f. Code commits: 42ab8c01 (the two call sites, sys_net helpers, 8 tests), 6537e912 (Miri
seam resolves a numeric host). Design: RW-31f-design.md (C100-D) sec. 1.2 row "announcer_udp.rs:1808, tr_dht.rs:1400-1470",
2.9 row "coord-97 / D-10303", 3.5 "S4d", 4 "S4d getaddrinfo", 6 "announcer_udp / tr_dht"; D-682, D-685, D-10608.

## 1. Hunks (all inside the D-647 grant, ranges on ff162a2f)

| file | grant | hunks (base lines) | what |
|---|---|---|---|
| sys_net.rs | 1784-1860 | 1810-1820 replaced; insert after 1842 | `sys_getaddrinfo` calls the new private `getaddrinfo_list` (the one `getaddrinfo()` call, hints with family/socktype/protocol/flags, returns the `AddrInfoList` guard); new `sys_getaddrinfo_bytes`, `sys_gai_strerror`; `#[cfg(test)] mod rw31f_s4d_tests` (6 tests). Lines 8 and 40-49 untouched. |
| announcer_udp.rs | 1778-1860 | 1780-1842 | `tr_announcer_udp__Mediator__dns_lookup` on `sys_getaddrinfo_bytes` / `sys_gai_strerror` / `tr_socket_address::from_storage`; the `AddrinfoUniq` guard is gone. All `//\|` upstream lines kept. |
| tr_dht.rs | 1400-1475 | 1404-1472 | `get_nodes_from_name` on the same helpers; the Miri seam; `#[cfg(test)] mod rw31f_s4d_dht_tests` (2 tests) after the impl block. Lines 521, 891-892, 995-996, 1559 and their neighbours untouched (nearest hunk ends at base 1472). The callers (568, 1390) are unchanged: the `*const c_char` parameter stays. |

No test file changed; existing tests are byte-identical (`git diff ff162a2f --stat` lists only the three files above).

## 2. Per design item

- Design 1.2 / 2.9 "inline `getaddrinfo` -> `sys_net::sys_getaddrinfo` with bytes name and protocol hint": done as a new
  function `sys_getaddrinfo_bytes(name: &[u8], service: &[u8], family, socktype, protocol, flags) -> Result<Vec<Option<sockaddr_storage>>, i32>`,
  not as a signature change of `sys_getaddrinfo` (its callers rpc_http.rs:13008/13015 and tests/c97_getaddrinfo.rs are
  outside the grant; c97 pins `Some("a\0b")` -> `EAI_NONAME`). Both share `getaddrinfo_list`, so there is one
  `getaddrinfo()` call in the crate. Name and service are read as C strings (up to the first NUL, as `szname.c_str()` and
  tr-dht.cc's `char const* name`); non-UTF-8 bytes pass through. Each `ai_addr` is copied into a zeroed `sockaddr_storage`
  (first `min(ai_addrlen, sizeof storage)` bytes; `None` for a null `ai_addr`), then `freeaddrinfo` runs (the existing
  `AddrInfoList` guard). The callers convert with `tr_socket_address::from_storage`, the safe twin of `from_sockaddr`
  (same family switch, same "Unsupported address family {}" debug line).
- D-682 / D-685 (DNS stays on `getaddrinfo`; failure text byte-equal): kept. The text's `error` argument is
  `sys_gai_strerror(rc)` = `gai_strerror(rc)` copied out; `error_code` is `rc` as before. Pinned by the unmodified
  `tests::announcer_udp_test::rw21_dns_lookup_failure_logs_the_cxx_text_shape` and `rw21_dns_failure_message_format_is_pinned`
  (both pass), plus the new byte-exact tests below for both call sites.
- Design 3.5 "S4d: DNS tests for the two call sites (numeric host, non-UTF-8 name byte, gai_strerror text)": 8 tests, sec. 5.
- Design 4 "S4d getaddrinfo: production -7": measured -7 (sec. 3).
- D-10608 Miri seam: sec. 6.

## 3. Unsafe per file (scripts/count-unsafe.sh; logs C104-S4d-unsafe-before.log on ff162a2f, C104-S4d-unsafe-after.log; rc 0 both)

| file | before | after | delta | sites |
|---|---|---|---|---|
| announcer_udp.rs | 13 | 9 | -4 | getaddrinfo, gai_strerror, freeaddrinfo guard, from_sockaddr(info->ai_addr) gone |
| tr_dht.rs | 44 | 39 | -5 | getaddrinfo, the two in the warning (cstr_to_sv(name), gai_strerror), from_sockaddr, ai_next, freeaddrinfo gone (6); +1 `CStr::from_ptr(name)` |
| sys_net.rs | 28 | 30 | +2 | the `getaddrinfo` block moved into `getaddrinfo_list` (0); new list walk in `sys_getaddrinfo_bytes` (+1); `sys_gai_strerror` (+1) |
| total (production; the new tests have no unsafe) | 2022 | 2015 | **-7** | design target -7 |

SAFETY texts of the new/moved blocks:
- sys_net.rs `getaddrinfo_list`: "node, serv and hints are live for the call (null for None); res is a valid out pointer that getaddrinfo sets." (text of the moved block, unchanged)
- sys_net.rs `sys_getaddrinfo_bytes`: "list.0 is the list getaddrinfo() returned (nodes valid until list drops); each ai_addr points at ai_addrlen readable bytes, of which at most size_of::<sockaddr_storage>() are copied into a live local; no reference outlives this block."
- sys_net.rs `sys_gai_strerror`: "gai_strerror returns a non-null NUL-terminated string for every code (static storage); it is copied before return."
- tr_dht.rs `get_nodes_from_name`: "callers pass a NUL-terminated host name (a C string literal, or shim::c_str of a live buffer) that outlives this call"

## 4. Departures (no behaviour change intended; texts for S5's DEVIATIONS rows, design sec. 6)

No new `[deviation: ...]` id is introduced (devcheck 0 findings); new code carries `[no-equivalent: ...]` notes and the
existing anchors announcer_udp.210/.211, tr_dht.004/.005, net.024.
- D1 announcer_udp.210 (reword): the service digits are `bformat!` passed as a byte string to `sys_getaddrinfo_bytes`, which makes the NUL-terminated copy; no 16-byte `szservice` array.
- D2 announcer_udp.211 (reword): the `gai_strerror` argument is `sys_gai_strerror(rc)` (copied out in sys_net), no SAFETY `let` in announcer_udp.rs.
- D3 tr_dht.005 (reword): `address` is the name bytes (`CStr::to_bytes`, as `cstr_to_sv`), `error` is `sys_gai_strerror(rc)`.
- D4 (new row for announcer_udp and tr_dht each, design sec. 6 "rows for sys_getaddrinfo"): "the addrinfo hints, the `addrinfo*` list and its `freeaddrinfo` / `unique_ptr` live in `sys_net::sys_getaddrinfo_bytes`; the caller gets the list's addresses as `sockaddr_storage` copies in list order and converts them with `tr_socket_address::from_storage` (net.024's safe form of `from_sockaddr`); the list is freed before the addresses are used, not at scope end."
- D5 (same rows): a null `ai_addr` gives `None`, as `from_sockaddr(nullptr)`; glibc and macOS never return one.
- D6 (tr_dht row): `#[cfg(miri)]` seam (sec. 6); production builds never compile it.
- `sys_getaddrinfo` (rpc_http's) is unchanged in behaviour: it now sets `hints.ai_protocol = 0` explicitly (was zeroed) and goes through `getaddrinfo_list`.
- Follow-up outside the grant (for S5 or a later unit): rpc_http.rs:13038 `[gap: Rust-only] evutil_gai_strerror ... needs an unsafe C-string read` can now call `sys_net::sys_gai_strerror` (evutil.c `evutil_gai_strerror` native branch = `gai_strerror`).

## 5. Tests (logs ci-logs/C104-S4d-*.log, each with .rc)

New (8; `cargo test -p libtransmission --lib rw31f_s4d`: `test result: ok. 8 passed`, C104-S4d-new.log rc 0):
- sys_net::rw31f_s4d_tests: `numeric_hosts_resolve_with_the_callers_hints` (announcer hints IPv4/IPv6, tr-dht hints AF_UNSPEC, wrong family is an EAI error), `name_and_service_end_at_the_first_nul_as_c_str`, `non_utf8_name_byte_is_passed_through_and_fails_with_the_gai_text`, `gai_strerror_is_the_platform_text` (Linux "Name or service not known", macOS "nodename nor servname provided, or not known" for EAI_NONAME), `announcer_dns_lookup_numeric_hosts` (IPv4, IPv6, IPv4-mapped -> None), `announcer_dns_failure_logs_the_raw_name_and_the_gai_text` (whole warning byte-exact with a 0xff name byte).
- tr_dht::rw31f_s4d_dht_tests: `get_nodes_from_name_numeric_host` (appends after existing nodes; under Miri checks both seam branches), `get_nodes_from_name_failure_adds_nothing_and_warns` (`#[cfg(not(miri))]`; whole warning byte-exact).

Own suites after the change (rc 0 each): announcer_udp `25 passed` (includes both rw21 pinning tests); dht_test `19 passed` (17 existing + 2 new whose module name contains "dht_test"; rerun after 6537e912); rw31f `100 passed` (92 + 8 new); c97_getaddrinfo `6 passed`; net_test `47 passed`; sys_net `6 passed`. fmt rc 0; clippy `--workspace --all-targets -D warnings` rc 0; devcheck rc 0 (0 findings).

Mutations (both killed; code restored with `git checkout` of the committed file):
- M1 `sys_getaddrinfo_bytes` does not stop at the first NUL (`let end = s.len()`): `name_and_service_end_at_the_first_nul_as_c_str` FAILED (C104-S4d-mutation-M1.log, rc 101).
- M2 `sys_gai_strerror` returns an empty text: `gai_strerror_is_the_platform_text` and `non_utf8_name_byte_..._gai_text` FAILED (C104-S4d-mutation-M2.log, rc 101); the unmodified rw21 shape test also rejects an empty text (`open > 0`).
Not run on the base: the new tests call `sys_getaddrinfo_bytes`, which does not exist there; behaviour is pinned by the unmodified rw21 tests and the 17 dht_test tests, which pass before (S4c logs) and after.

## 6. Miri seam (D-10608) and part 2

Seam (tr_dht.rs, `get_nodes_from_name`, between the port string and the lookup):
```
#[cfg(miri)]
let found: Result<Vec<Option<libc::sockaddr_storage>>, i32> = { ...; Ok(tr_address::from_string(name).map(|a| Some(tr_socket_address::to_sockaddr(&a, port_in).0)).into_iter().collect()) };
#[cfg(not(miri))]
let found = crate::sys_net::sys_getaddrinfo_bytes(name, &port_str, ai_family, ai_socktype, ai_protocol, ai_flags);
```
Under Miri a numeric host gives its one address (std-based `tr_address::from_string`, no FFI) and any other name
succeeds with no address (no warning, no `gai_strerror`). Chosen over B101's `if cfg!(miri) { return; }` because the
name read, port formatting and node loop still run under Miri, and `DhtTest_usesBootstrapFile` (numeric bootstrap node
91.121.74.28) keeps its assertion: with an early return it fails under Miri (`pinged_.len()` 0 vs 1; seen in the first
run of this stage). Only the DHT site has the seam; the announcer keeps the real call (its Miri classification is unchanged).

Miri evidence (ci-logs/C104-S4d-miri.log, rc 0, `=== miri run: failing rows=0 known=0 xargs_rc=0`; command
`MIRI_ONLY='rw31f_s4d_get_nodes_from_name_numeric_host|DhtTest_usesBootstrapFile|DhtTest_initsWithCorrectSockets' scripts/miri.sh dht_test tr_dht::rw31f_s4d_dht_tests`):
- `tr_dht::rw31f_s4d_dht_tests::rw31f_s4d_get_nodes_from_name_numeric_host`: `test result: ok. 1 passed`, no UB, no unsupported op, no FFI warning, no leak.
- `tests::dht_test::DhtTest_usesBootstrapFile` and `DhtTest_initsWithCorrectSockets` (existing fixture tests; `create()` reaches `get_nodes_from_name("dht.transmissionbt.com")` and the bootstrap file): `1 passed`, no UB, no unsupported op; but each ends with 3 Miri "memory leaked" errors, allocations made in `shim::gtest::begin` (gtest.rs:640) and the fixture through `torrent::bug01_doomed_swarm_tests::CountingAlloc`: test-harness state, not the seam (the seam test has none). miri.sh classifies them "clean" (it greps "1 passed" first). For a finding/home by the COORD.
- ci-logs/miri-p4.log restored with `git checkout` after each run.

Part 2 (after the rebase over B101; not done here):
- Tests: `tests::dht_test::DhtTest_BUG96_callbackInsidePeriodic`, `tests::dht_test::DhtTest_BUG96_callbackInsideSearch`
  (B101, dht_test.rs appended; docs/audit/batches/B101/BUG-96-note.md). They are plain `#[test]`s that call `create()`,
  which reaches `get_nodes_from_name("dht.transmissionbt.com")`: with this seam that is a non-numeric name -> no node, no
  FFI. B101's temporary `if cfg!(miri) { return; }` line is NOT needed and must not be added.
- scripts/miri.sh: `dht_test` is already in `DEFAULT_MODULES` (scripts/miri.sh:17), so a default run picks both tests up; no
  module line to add. If part 2 wants them named explicitly, the line is the module list entry `dht_test` (present) and
  the run command is `MIRI_ONLY=BUG96 scripts/miri.sh dht_test` (Stacked Borrows) and `MIRI_TREE=1 MIRI_ONLY=BUG96 scripts/miri.sh dht_test`;
  accept `1 passed` per test, no UB. If they show the same gtest/CountingAlloc leak errors as the fixture tests above,
  that is the harness, not BUG-96 (B101 note: both clean with the temporary line).
- docs/phase4/miri-list.md (row M-01 says `dht_test` x12 not runnable, libevent era): its status text is stale since S2;
  part 2 or S5 rewords it with the new results (the two BUG-96 tests, usesBootstrapFile and initsWithCorrectSockets now `1 passed`).

Part 2 result (worker 104-R1, COORD 104, 2026-11-22; C100-R rebased on A105 3a2f1ce3):
- No `cfg!(miri)` early return in tr_dht.rs or dht_test.rs after the rebase (grep: none), so nothing removed.
- Command `MIRI_ONLY=BUG96 scripts/miri.sh dht_test` (Stacked Borrows, default flags), log ci-logs/C104-R-miri-bug96.log,
  rc 0 (ci-logs/C104-R-miri-bug96.log.rc), `=== miri run: failing rows=0 known=0 xargs_rc=0`, summary `2 clean`; load
  4.10 at start, 10.33 at end.
- `tests::dht_test::DhtTest_BUG96_callbackInsidePeriodic`: `test result: ok. 1 passed`, no UB, no unsupported op, no leak.
- `tests::dht_test::DhtTest_BUG96_callbackInsideSearch`: `test result: ok. 1 passed`, no UB, no unsupported op, no leak.
- The only diagnostic in each is Miri's one-time warning "sharing memory with a native function called via FFI" at
  vendor/openssl/src/rand.rs:36 (`RAND_bytes` from `tr_dht_impl::init_state`, tr_dht.rs:1179), the native-lib note, not
  a finding. No `shim::gtest::begin` leak lines (HK-37) in these two tests (they do not use the gtest fixture).
- Tree Borrows (`MIRI_TREE=1`) not run (not asked in this task).
- ci-logs/miri-p4.log restored with `git checkout` after the run.

## 7. Load and disk
Load before cargo runs 14.5-19.5 (one start at 20.58 waited out by the devcheck run; next check 19.46). Disk 67 GiB free
at start, 61 GiB after the Miri sysroot build.
