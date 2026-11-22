# RW-31f S4d hand-off (worker 104-S4d), for the code review

State: branch C100-S4d, code commits 42ab8c01 and 6537e912 on ff162a2f. Record: S4d-record.md (hunks, unsafe per file
13/44/28 -> 9/39/30 = -7, SAFETY texts, departures D1-D6, tests, mutations M1/M2, Miri seam and part-2 instructions).
Own tests, fmt, clippy `--workspace --all-targets -D warnings`, devcheck all rc 0.

## What changed
- sys_net.rs: `getaddrinfo_list` (private; the crate's one `getaddrinfo()` call, returns the `AddrInfoList` guard);
  `sys_getaddrinfo` (rpc_http's) now uses it, otherwise unchanged; new `sys_getaddrinfo_bytes` (C-string name/service
  bytes, caller's hints incl. protocol, result = `Vec<Option<sockaddr_storage>>` copies in list order) and
  `sys_gai_strerror` (copied text). 6 tests.
- announcer_udp.rs `tr_announcer_udp__Mediator__dns_lookup`: on the helpers; first entry via `from_storage`.
- tr_dht.rs `get_nodes_from_name`: on the helpers; `*const c_char` parameter kept (callers 568/1390 are outside the
  grant), read once with `CStr::from_ptr`; `#[cfg(miri)]` seam; 2 tests.

## Points for the reviewer
1. Byte-equal failure text (D-682/D-685): `error` = `gai_strerror(rc)` bytes, `error_code` = `rc`; rw21 tests unmodified and passing; new byte-exact tests for both sites (one with a 0xff name byte).
2. C-string semantics: `sys_getaddrinfo_bytes` stops at the first NUL (as `c_str()`); `sys_getaddrinfo(&str)` keeps `EAI_NONAME` for an embedded NUL (c97 test). Mutation M1 covers the former.
3. `from_storage` vs `from_sockaddr`: same family switch and debug text; the copy is `min(ai_addrlen, sizeof storage)` bytes into a zeroed storage; null `ai_addr` -> None (as `from_sockaddr(nullptr)`).
4. Lifetimes: the list is freed inside `sys_getaddrinfo_bytes` before return; callers hold only copies (no pointer into the list escapes).
5. Miri seam only in tr_dht (production never compiles it): numeric host -> its address via std-based `tr_address::from_string`; other names -> no address, no warning.
6. Open for the COORD: the DhtTest fixture tests pass under Miri ("1 passed", no UB) but report 3 leak errors from `shim::gtest::begin`/`CountingAlloc` (harness state); miri.sh classifies them clean. S5: DEV row texts (record sec. 4), stale miri-list.md M-01 status, rpc_http.rs:13038 gap can use `sys_gai_strerror`.
