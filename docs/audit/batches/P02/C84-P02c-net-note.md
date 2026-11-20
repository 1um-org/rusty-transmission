# PORT-02c text helpers and sockets, 1:1 form (C84-N)

Base: `port` 88caea24, branch C84-N. Files: `crates/libtransmission/src/net.rs` (evutil helpers at the end), `sys_net.rs`, `tests/port02c_net_regress.rs` (new), `tests/mod.rs` (one line). Logs: `ci-logs/C84-N-*.log`.

## Form
line-check requires a section to hold the whole upstream file in order, so each file got one new `//@ upstream: third-party/libevent/evutil.c` section with all 2765 C lines as `//|` (not-ported stretches carry one `// [no-equivalent: ...]` note per stretch), the ported Rust directly under its C lines. line-check: net.rs 3 sections 4251 lines OK, sys_net.rs 1 section 2765 lines OK (`C84-N-linecheck.log`); no existing `//|` or `//@` line changed or removed.
- Code lines unchanged: order-insensitive diff of non-comment, non-blank lines (`C84-N-codediff.log`): sys_net.rs empty; net.rs differs only by `pub(crate)` on `inet_ntop`, `inet_pton4`, `inet_pton6`, `inet_pton6_scope` (so the tests reach them; no other API change). Whole-item moves only: net.rs functions reordered to the C order (ntop, pton_scope, pton4, pton6, parse_sockaddr_port); in sys_net.rs the three socket functions moved to the end of the file under the section.

## C lines mapped (with Rust directly below)
net.rs: `evutil_inet_ntop` 1896-1989 (94 lines; 1943-1979, the zero-run compression, is std's Ipv6Addr Display), `evutil_inet_pton_scope` 1991-2024 (34), `evutil_inet_pton` 2026-2136 (111: v4 2032-2043, v6 2044-2130), `evutil_parse_sockaddr_port` 2138-2243 (106). sys_net.rs: `evutil_make_socket_nonblocking` 317-344 (28), `evutil_make_listen_socket_reuseable` 364-377 (14), `evutil_closesocket` 453-461 (9).
## C lines not mapped (reasons, as notes in the code)
- both files: all other evutil.c lines (not used by Transmission), incl. `evutil_socketpair` (202; no Rust code makes a socketpair) and `evutil_fast_socket_nonblocking`, `_reuseable_port`, `_ipv6only`, `tcp_listen_socket_deferred`, `closeonexec`.
- ntop 1898-1899 libc branch (EVENT__HAVE_INET_NTOP 0), signature (Rust takes a tr_address and a slice); pton 2029-2031 same for inet_pton and the af dispatch (one Rust fn per family), 2131-2136 unknown family `-1`; pton_scope `af`/`indexp` (scope id dropped, tr_address has no field); parse_sockaddr_port 2199-2201 and the sockaddr_in/in6 fill, `*outlen`, `sin6_scope_id` (Rust returns address and port).
- nonblocking: `_WIN32` ioctlsocket branch 320-327; event_warn logging 332, 337; the `!(flags & O_NONBLOCK)` test 335 (Rust sets O_NONBLOCK always, idempotent). closesocket: `_WIN32` branch, and the Rust drops the int result.
## Rust lines with no C counterpart
`c_isspace`, `c_strtoul10`, `c_atoi`, `scan_dotted_quad` (stand-ins for libc isspace/strtoul/atoi/sscanf; note `[gap: Rust-only]`); the `(a, b)` returns of parse_sockaddr_port.

## Tests migrated: `tests/port02c_net_regress.rs` (7 tests, all pass on the code as it is; no finding)
| C case (regress_util.c) | Rust | rows |
|---|---|---|
| `ipv4_parse` (116-159; table 77-82) | `ipv4_parse` | 6 of 6 (row 83 is the NULL end marker) |
| `ipv6_parse` (161-212; table 91-112) | `ipv6_parse` | 22 of 22 (row 113 NULL marker) |
| `ipv6_parse_scope` (227-270; table 220-224) | `ipv6_parse_scope` | 5 of 5, address words checked; the scope-id column (262-265) not checked: the Rust drops the scope id; not observable: upstream net.cc:485-500, net.cc:718/744-748 and rpc-server.cc:431 discard sin6_scope_id; covered by DEV net.031, no new DEV row |
| `sockaddr_port_parse` (292-345; table 279-288) | `sockaddr_port_parse` | 10 of 10 (the `len != sizeof` checks do not apply: Rust returns no length) |
| `sockaddr_port_format` (348-382) | `sockaddr_port_format` | steps 358-373 (2 of 3), through `tr_socket_address::display_name`; the `ss_family = 99` step (375-379) not applicable: `evutil_format_sockaddr_port_` is not ported |
| `sockaddr_predicates` (404) | not migrated | `evutil_sockaddr_is_loopback_` is not ported |
| regress_util.c socket cases | none maps | regress_util.c has only `evutil_closesocket` at 702 inside an unrelated test |
| regress.c:410-412, 3115 (`evutil_make_socket_nonblocking` on socketpair / dgram fds) | `sys_make_socket_nonblocking_on_socketpair` | both ends, twice, WouldBlock read, bad fd -1 |
| evutil.c reuseable (no library test); closesocket: regress.c:498 `tt_assert(!evutil_closesocket(pair[1]));` asserts the int result (0) | `sys_reuseable_and_close` | SO_REUSEADDR off then on, close of a socketpair end then the peer reads EOF (race-free), bad fd -1. regress.c:498 not migrated: sys_close returns () (result dropped, evutil.c:454 note) |
Each row has its C line above it; expected values are the C table values, unchanged. Existing tests (`rw08_*`, `rw31a_*`, `RW31_*`, net_test): no changed line, none removed. `cargo test -p libtransmission --lib -- net_test rw08_ rw31 RW31_ sys_net port02c`: 71 passed (64 existing + 7 new), `C84-N-clippy-test3.log`. clippy `-p libtransmission --all-targets -D warnings` rc 0; `cargo fmt --all --check` rc 0 (`C84-N-fmt.log`).

## Findings
None: every C row passes on our code with the C expected value.

## Unsafe (count-unsafe.sh, `C84-N-unsafe-after.log`)
net.rs 4 unsafe / 4 SAFETY before and after; sys_net.rs 25 / 25 before and after (28/25 raw grep counts include comment text, equal before/after); TOTAL 1752 unchanged. Removed 0, moved 3 (the three sys_net functions to the file end, each keeps its `// SAFETY:` directly above its `unsafe`).

## Review fixes (commit "C84 PORT-02c-net: review fixes")
1. sys_net.rs: the `close(fd)` Rust now sits directly under `//| 	return close(sock);`; the `[no-equivalent: _WIN32 ...]` note follows `//| }`.
2. sys_net.rs: the two `[no-equivalent: ...]` notes moved above the `//| int` of the next function (no longer splitting a C header), with the reviewer's texts (evutil.c 346-362, 379-451).
3. net.rs: one `[no-equivalent: ...]` note after the IPv4-compatible block of `evutil_inet_ntop` (1927 `words[5] == 0xffff`, 1933-1937; std prints the mapped form).
4. tests/port02c_net_regress.rs `sys_reuseable_and_close` (a test added by this unit, so no existing test changed): the racy `sys_make_listen_socket_reuseable(fd)` on the closed fd (expected -1) replaced by a socketpair check: close one end with `sys_close`, the peer reads 0 bytes (EOF). Lines 356 (`sys_close(fd)`) and the `-1` on fd -1 kept.
5. This note: closesocket regress.c:498 and scope-id entries above.
Code lines unchanged; no `//|`/`//@` line edited or reordered; unsafe counts unchanged (net.rs 4/4, sys_net.rs 25/25). Logs `ci-logs/C84-N-fix-*.log`.
