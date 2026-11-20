# PORT-02b libnatpmp message code, 1:1 form (A78, D-8445)

Base: `port` e245bc16 (worktree branch A78-P02b). File: `crates/libtransmission/src/port_forwarding_natpmp.rs`. Logs: `ci-logs/A78P-P02b-*.log`.

## What changed
- 625 `//|` lines added, 0 production lines changed. Proof: `git diff -U0 port -- crates/libtransmission/src/port_forwarding_natpmp.rs | grep '^[+-]' | grep -v '^+++\|^---' | grep -vE '^[+-]\s*//'` prints nothing (`ci-logs/A78P-P02b-codediff.log`, 0 bytes); no line removed. Besides the `//|` lines: `// [no-equivalent: ...]` and `// [gap: Rust-only] ...` notes, and `// natpmp.c:N` / `// natpmp.h:N` reference comments (see "Order").
- Two new line-check sections in the client part (after the `tr_natpmp` part, which is unchanged): `//@ upstream: third-party/libnatpmp/natpmp.h` (whole file, 222 lines, from the `NATPMP_PORT` constant) and `//@ upstream: third-party/libnatpmp/natpmp.c` (whole file, 403 lines, from `impl natpmp_client`). `line-check` rc 0, 4 sections, 917 lines (`A78P-P02b-linecheck.log`).
- New test file `tests/p02b_natpmp_regress.rs` (6 tests) and one line in `tests/mod.rs`. `tests/port_forwarding_natpmp_test.rs` and every existing test unchanged: no changed test line, no test removed.

## Order (review FIX round 1, D-8446)
Every C line now has its Rust item directly below it, except the two in-function branch swaps, which keep `// natpmp.c:N` references:
- natpmp.h: `struct natpmp_client` under `} natpmp_t;` (61-69); `struct natpmp_response` plus its `Default` impl under `} natpmpresp_t;` (71-86); each `const NATPMP_*` directly under its `#define` (UDP before TCP; CLOSEERR after CANNOTGETGATEWAY; GETTIMEOFDAYERR after FCNTLERROR; TRYAGAIN last).
- natpmp.c: `fn strnatpmperr` under 335-401 after the impl block, one match arm under each `case` (arm order was already the C order).
- Moved byte-identically (whole items, no token changed): `fn strnatpmperr`, `struct natpmp_response`, `impl Default for natpmp_response`, `struct natpmp_client`, and the consts `NATPMP_PROTOCOL_UDP`, `NATPMP_PROTOCOL_TCP`, `NATPMP_TRYAGAIN`, `NATPMP_ERR_CLOSEERR`, `NATPMP_ERR_GETTIMEOFDAYERR` (other `NATPMP_ERR_*` consts keep their relative order, only the lines between them changed). Proof: sorted added vs sorted removed non-comment lines vs 80308da4 are equal (`ci-logs/A78P-P02b-codediff.log`).
- The licence note of natpmp.c now follows natpmp.c:29 `*/` and precedes natpmp.c:30 `#ifdef __linux__`.
- natpmp.c `readnatpmpresponseorretry` (296-330): the Rust tests `n >= 0` first, C tests `n < 0` first; the retry branch lines carry `// natpmp.c:N` references.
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

## Review FIX round 1 (D-8446)
`natpmp_bad_version_opcode_and_unexpected_type`: the 130-while-128 block used private port 1, so read_response returned TRYAGAIN at natpmp.c:278-281 and never reached natpmp.c:322-326. It now sends private port 0 (equal to the zeroed pending_request[4..6], natpmp.c:272 true) and asserts `response.mapped_public_port == 2` and `response.lifetime == 3` after the loop (set only at natpmp.c:274-276, i.e. only when read_response returned 0; `kind` alone is not proof, it is set at natpmp.c:266 before the private-port check). Mutation with private port 1 fails these asserts (`ci-logs/A78P-P02b-fix2-mutation.log`). It passes on the unchanged production code. Re-run: `port_forwarding_natpmp` + `p02b_natpmp_regress` + `tests::port_forwarding_natpmp_test` 11 passed (`ci-logs/A78P-P02b-fix1-after.log`), line-check rc 0 (`-linecheck.log`), clippy rc 0, fmt rc 0.
