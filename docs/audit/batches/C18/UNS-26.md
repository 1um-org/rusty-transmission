# UNS-26: libnatpmp -> safe Rust port + natpmp state machine

Changed
- `port_forwarding_natpmp.rs`: the libnatpmp FFI is gone from the library. `natpmp_client` (replaces `natpmp_t`) speaks RFC 6886 over a connected non-blocking `std::net::UdpSocket`: public-address request (2 bytes), map/unmap request (12 bytes, big-endian), reply parsing with the exact libnatpmp checks (source = gateway, version, opcode 128..130, result codes 1..5 -> `NATPMP_ERR_*`, private-port echo, reply-type check), retry timer (250 ms, doubling, 9 tries) and the same return codes (bytes sent / 0 / negative), so every `log_val` line is unchanged. Gateway: first `/proc/net/route` entry with destination 0 and non-zero gateway. `strnatpmperr` ported with the Unix wording.
- `tr_natpmp__State` is a real enum; `pulse` is the same eight stages in the same order, each a `match self.state_`; one send helper (`send_mapping_request`) and one receive helper (`recv_response`) log the call and return `(code, reply)`.
- Upstream quote in the unmap branch restored (the four `local_port_.clear()...` lines BUG-43d had dropped), so line-check passes again.
- Test seam: `tr_natpmp::set_forced_gateway` / `reset_command_wait` (pub(crate)); no effect unless a test sets them.
- Cargo: separate commit "UNS-26: deps" moves `tr-libnatpmp-sys` to `[dev-dependencies]` (oracle, Pattern P3). Cargo.lock unchanged (checked with `cargo metadata --locked --offline`, full build and tests after the move).

Tests
- `tests/port_forwarding_natpmp_test.rs::natpmp_mock_gateway_transcript`: UDP mock gateway on 127.0.0.1:5351, 8 scenarios (map+unmap, network failure, foreign-port reply, foreign-type reply, lost first request, bad version, connection refused, out of resources); transcript of log lines and `PulseResult`s compared with an embedded expectation. Recorded on the FFI build (`ci-logs/gr-C18-UNS-26-before.log`, 5/5 runs ok), same test unchanged on the port (`ci-logs/gr-C18-UNS-26-after.log`, 5/5 ok, transcript byte-identical).
- `natpmp_client_matches_libnatpmp` (800 request/reply cases incl. every version/opcode/result code, matching and foreign private port, bad protocol) and `natpmp_error_strings_match_libnatpmp` (codes -200..10): safe client vs the vendored C library.
- Module tests `port_forwarding_{natpmp,upnp}::tests_bug43d::*` still pass (7).

Unsafe (scripts/count-unsafe.sh): port_forwarding_natpmp.rs 20 (after UNS-17b; 22 before it) -> 1 (`tr_strerror` text). The oracle test file adds 10 (SAFETY-commented FFI calls into the C oracle, test only).

Behaviour differences
- Non-Linux hosts: the default gateway lookup returns `NATPMP_ERR_CANNOTGETGATEWAY` (libnatpmp had sysctl/Windows variants). The project targets Linux containers only.
- A reply shorter than 16 bytes is parsed from a zero-filled buffer (libnatpmp read uninitialised stack bytes).
- errno in a failure log line is whatever the failing `recv` left, as before.
