# PORT-02b libnatpmp message code, 1:1 form (A78, D-8445)

Base: `port` dd5ec8ea (worktree branch A78-P02b). File: `crates/libtransmission/src/port_forwarding_natpmp.rs`. Logs: `ci-logs/A78P-P02b-*.log`.

## What changed
- 625 `//|` lines added, 0 production lines changed. Proof: `git diff -U0 port -- crates/libtransmission/src/port_forwarding_natpmp.rs | grep '^[+-]' | grep -v '^+++\|^---' | grep -vE '^[+-]\s*//'` prints nothing (`ci-logs/A78P-P02b-codediff.log`, 0 bytes); no line removed. Besides the `//|` lines: `// [no-equivalent: ...]` and `// [gap: Rust-only] ...` notes, and `// natpmp.c:N` / `// natpmp.h:N` reference comments (see "Order").
- Two new line-check sections in the client part (after the `tr_natpmp` part, which is unchanged): `//@ upstream: third-party/libnatpmp/natpmp.h` (whole file, 222 lines, from the `NATPMP_PORT` constant) and `//@ upstream: third-party/libnatpmp/natpmp.c` (whole file, 403 lines, from `impl natpmp_client`). `line-check` rc 0, 4 sections, 917 lines (`A78P-P02b-linecheck.log`).
- New test file `tests/p02b_natpmp_regress.rs` (6 tests) and one line in `tests/mod.rs`. `tests/port_forwarding_natpmp_test.rs` and every existing test unchanged: no changed test line, no test removed.

## Order (why some C lines are not directly above their Rust line)
line-check requires each section to hold the whole upstream file in file order, and production code could not move. Where the Rust order differs from the C order, the C lines sit at their C-order place and say so; the Rust line then carries a `// natpmp.c:N` / `// natpmp.h:N` reference:
- natpmp.h: the constants are one block (`NATPMP_PROTOCOL_*`, then lines 96-135 above `NATPMP_TRYAGAIN`): the Rust declares TCP before UDP, TRYAGAIN first and `CLOSEERR`/`GETTIMEOFDAYERR` last. The struct lines 61-86 sit there too; `natpmp_response` and `natpmp_client` fields name the natpmp.h line of each C field.
- natpmp.c `strnatpmperr` (333-403) is the last C function but the Rust `strnatpmperr` is defined first (above `default_gateway`). Its C lines are at the end of the section (after `read_response_or_retry`); each Rust arm has a `// natpmp.c:L1,L2 case ...` reference.
- natpmp.c `readnatpmpresponseorretry`: the Rust tests `n >= 0` first, C tests `n < 0` first; lines 296-320 are above `if n >= 0` and the retry branch lines carry `// natpmp.c:N` references.
- natpmp.c `readnatpmpresponse` 271-281: the Rust returns early on the private-port mismatch (branches swapped); the C block sits above that `if`.

## C lines with no Rust counterpart (each followed by a `[no-equivalent: ...]` note)
license text (natpmp.h:1-28, natpmp.c:1-29); include guard and includes/platform typedefs/`_WIN32` shims (natpmp.h:29-31, 34-53; natpmp.c:30-63); `NATPMP_RESPTYPE_*` (natpmp.h:87-92); prototypes and `extern "C"` (natpmp.h:136-222); locals and null checks (`!p`, `!response`; Rust takes references); `_WIN32` ioctlsocket branch (natpmp.c:78-81); the second fcntl call (one `set_nonblocking`); `closenatpmp` (104-111, the `UdpSocket` closes on drop); `getnatpmprequesttimeout` (147-163, nothing calls it); commented-out C (119-124, 169); `resultcode`/`epoch` fields (natpmp.h:73-74; `epoch` is not kept, `resultcode` is a local); the `_WIN32` text and `ENABLE_STRNATPMPERR` guard of strnatpmperr (334, 349-351, 402).
## Rust lines with no C counterpart (each has a `[gap: Rust-only]` note)
`default_gateway` (both cfg variants; C calls `getdefaultgateway()` from `getgateway.c`, not ported, DEV port_forwarding_natpmp.010; reads `/proc/net/route`); `natpmp_client::new` and `natpmp_response::default` (C memset/zeroed structs); `self.socket = Some(socket)`; the no-socket case in `send_pending_request` and `read_response`; the flattened union; the `Ok` arm of the `recv_from` match.

## Test mapping: library test or program -> Rust test, or reason
| C | Rust |
|---|---|
| `natpmpc.c` default run (initnatpmp, sendpublicaddressrequest, read loop, "TRY AGAIN") | `natpmpc_public_address_flow` |
| `natpmpc.c -a ...` (sendnewportmappingrequest args, protocols tcp/udp, lifetime 3600 default, 0 removes, 0/0 removes all) | `natpmpc_add_mapping_flow` (6 cases, request bytes and reply fields) |
| `natpmpc.c` prints `strnatpmperr(r)` of a failed read; server result codes | `natpmpc_server_result_codes_and_messages` |
| `natpmpc.c` `handlenatpmpbadreplytype` (reply of an unexpected type) and natpmp.c version/opcode checks | `natpmp_bad_version_opcode_and_unexpected_type` |
| natpmp.c:181-182 (bad protocol), which natpmpc never reaches | `natpmp_invalid_protocol_is_refused` |
| natpmp.c:272-281 (old reply for another private port) | `natpmp_mapping_reply_for_another_private_port_is_ignored` |
| `natpmpc.c` `addr_is_reserved`, argument parsing, `usage`, `-g` parsing | not applicable: CLI code, no counterpart in Rust (`-g` is `init(Some(gateway))`, used by every test) |
| `testgetgateway.c` | not applicable: tests `getgateway.c`, not ported (DEV port_forwarding_natpmp.010) |
| `JavaTest.java`, `natpmp-jni.c`, `libnatpmpmodule.c`, `setup*.py`, `natpmpc.1` | not applicable: language bindings, build files and man page; no test of the message code |
| wrong packet source (natpmp.c:236-237) | not testable on loopback: a connected UDP socket drops other senders in the kernel; the oracle test keeps the case it can reach |
| the 9-retry chain (natpmp.c:302-304) | not run: 127.75 s of back-off; the first retry is covered by `natpmp_mock_gateway_transcript` |
Expected values are read from natpmp.c / natpmp.h (line numbers in the test comments), not taken from the oracle; the oracle comparison stays in `tests/port_forwarding_natpmp_test.rs`.

## Tests before / after
`cargo test -p libtransmission --lib -- port_forwarding_natpmp p02b_natpmp_regress` (`A78P-P02b-test-after.log`): existing 5 tests (`natpmp_mock_gateway_transcript`, `natpmp_client_matches_libnatpmp`, `natpmp_error_strings_match_libnatpmp`, 2 `tests_bug43d`) pass; after: 11 pass (5 + 6 new). All 6 new tests pass on the code as it is; no finding. The code is unchanged, so the existing 5 are the before counts.
Also: clippy `-p libtransmission --all-targets -D warnings` rc 0, `cargo fmt --all --check` rc 0 (`A78P-P02b-clippy.log`, `-fmt.log`; the new test file was formatted with rustfmt, 15 diffs fixed).
