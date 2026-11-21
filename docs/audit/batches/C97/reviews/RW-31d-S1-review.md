# RW-31d S1 review: rpc_http.rs (commit 116642cf)

Reviewer: worker 97-8 (opus), COORD 97 track C. Scope: `crates/libtransmission/src/rpc_http.rs`, tests
`crates/libtransmission/src/tests/rw31d_codec.rs` and `rw31d_codec_golden.rs`, against
`upstream/third-party/libevent/{http.c,buffer.c,evutil.c,evutil_time.c}`. No code edited.

## Verdict: ACCEPT WITH CHANGES

No MUST-FIX. Two SHOULD-FIX (one wrong constant that only bites on 32-bit targets, one missing differential test for
the Rust-only libc stand-ins), the rest are NOTEs. The port is close and careful. It reproduces the C quirks too:
NUL-terminated views, `strchr` matching the terminator, `strsep`/`strrchr` on the C string, a leading-NUL header line
ending the head, `HTTP/1.x` error pages for x.0 requests, and CONNECT rewriting `req->uri` at its '@'.

## Method and evidence

- Mechanical check of the D-695 form: a script took every `//|` line, normalized only the single leading space, and
  looked it up verbatim in the `//@ upstream:` file. All lines but one are verbatim. The exception is http.c 2253,
  which ends in a trailing blank in the C. Order is monotone except two intended reuses: the `evutil_strtoll`
  signature and the CRLF case of `evbuffer_search_eol` quoted inside `evbuffer_readln`.
- Coverage check: every line of the ported http.c functions (from `evhttp_response_needs_body` to
  `evhttp_uri_parse_authority`) is quoted, except the parts marked `[no-equivalent]`: the 404 page of
  `evhttp_handle_request` (3504-3534), the bodies of `evhttp_find_vhost` and `evhttp_find_alias`, and the final
  `return host;` of `evhttp_request_get_host` (see N2).
- Unused-branch check, against rpc_server.rs at this commit. Transmission calls `evhttp_new`, `evhttp_set_gencb`,
  `evhttp_set_allowed_methods(GET|POST|OPTIONS)`, bind/accept, the header and request accessors,
  `evhttp_request_get_host` and `evhttp_send_reply`. It makes no call to `evhttp_set_cb`, vhosts or aliases,
  `set_max_headers_size`/`set_max_body_size`, `set_default_content_type`, `evhttp_set_flags` (LINGERING_CLOSE),
  chunk or header callbacks, `evhttp_set_timeout` or chunked replies. The branches marked not ported are unused.
  Defaults come from `evhttp_new_object` (http.c 3678-3686) and the connection copy (4260-4261).
- `scripts/dev.sh cargo test -p libtransmission --lib rw31d_codec`: 28 passed, 0 failed (25 codec, 3 golden, the
  golden server run included).

## Findings

### SHOULD-FIX

**S1. `MAX_BODY_SIZE` is `usize::MAX`; the C limit is `EV_UINT64_MAX`.** rpc_http.rs:577-580.
`evhttp_new_object` calls `evhttp_set_max_body_size(http, EV_SIZE_MAX)`, but the parameter is `ev_ssize_t`. So
`EV_SIZE_MAX` arrives as -1 and takes the `< 0` branch: `default_max_body_size = EV_UINT64_MAX` (http.c 3893-3898).
The connection copies it into its `ev_uint64_t max_body_size` (4261, http-internal.h 68). The comment "the body limit
EV_SIZE_MAX" is wrong.
- On 64-bit targets the two values are equal, so there is no divergence today, and no 32-bit target is built.
- On a 32-bit target the uses would diverge. These are rpc_http.rs:1197 (chunk), 1423-1424 (read_body) and 2436-2438.
  At 2436-2438, `MAX_BODY_SIZE <= i64::MAX` becomes true and `ntoread > 4 GiB` would `lingering_fail` where C does
  not.

Fix: `pub(crate) const MAX_BODY_SIZE: u64 = u64::MAX;` with the http.c 3893-3898 lines quoted.

**S2. The `[gap: Rust-only]` strtoll and sscanf `%d` stand-ins have no libc-differential test.** rpc_http.rs:81-144.
I checked them by reading against glibc's and BSD's strtol/vfscanf and found them behaviour-equal on every input
class:
- leading `isspace` (C locale) and an optional sign;
- `0x` skipped only when a hex digit follows, so "0x" leaves endp at 'x' as glibc's `noconv` path does;
- saturation at LLONG_MAX/LLONG_MIN with every digit consumed;
- "-0" giving 0;
- no digits giving endp = s;
- `%d` storing `(int)` of a long-saturated value, so "HTTP/4294967297.1" is version 1.1 in both.

`gmtime` already has such a differential test (`rw31d_codec_gmtime_matches_libc`). These two parse untrusted bytes
into lengths and versions, so they deserve one too. Proposed test: a corpus of inputs compared with `libc::strtoll`
(bases 10 and 16) and `libc::sscanf("HTTP/%d.%d%c")` in the test module. Corpus:
- "", " ", "+", "-", "-0", "+5", "\t5", " \x0b5";
- "0x", "0xg", "0X1f", "-0x10";
- "9223372036854775807", "9223372036854775808", "-9223372036854775809", "FFFFFFFFFFFFFFFFF", 40 digits;
- "HTTP/ 1.1", "HTTP/+1.-1", "HTTP/4294967297.1", "HTTP/-1.1", "HTTP/1.1\0x".

Codec-level cases missing from rw31d_codec.rs:
- Content-Length overflow ("99999999999999999999": accepted as i64::MAX, waits);
- a chunk size that saturates;
- "Content-Length:\t5" (strtoll skips the HT that the `strspn(" ")` left);
- duplicate Content-Length (first one wins).

### NOTE

**N1. D-695 form, type models.** `Method`, `MessageReadStatus`, `EvhttpRequestError`, `EvhttpRequestKind`, the
`EVHTTP_REQ_*` flags and `EvhttpRequest` (rpc_http.rs:486-645) cite their header line ranges but do not quote the C
as `//|`. Bit values and order match http.h 492-502 and http-internal.h 21-34. Quote them, or record that type
definitions are exempt.

**N2.** The final `return host;` of `evhttp_request_get_host` (http.c 4173) is not quoted (rpc_http.rs:3176-3179).

**N3. `evutil_date_rfc1123` with `datelen == 0`.** `evutil_vsnprintf` returns 0 when `buflen == 0` (evutil.c
1872-1873). The Rust returns the full length (rpc_http.rs:397-398). This is unreachable: the only caller passes 50.

**N4. `time(NULL)` and `gmtime` edge cases (unreachable).**
- Before the epoch, `-(e.duration().as_secs())` truncates toward zero; libc `time()` floors -1.5 s to -2
  (rpc_http.rs:355-358).
- For |t| beyond about 6.7e16 s, `gmtime` truncates the year to i32. glibc `gmtime_r` fails there with EOVERFLOW
  (rpc_http.rs:333). `1900 + tm.tm_year` (390) can then overflow and panic in a debug build.

Neither case is reachable from a real clock.

**N5. IPv6 literal check.** `bracket_addr_ok` uses `crate::net::inet_pton6`, the port of libevent's internal
`evutil_inet_pton`. That is correct, because evutil.c 1893 has `#define USE_INTERNAL_PTON` (the generated
event-config.h has `EVENT__HAVE_INET_PTON 1`, so this define is what selects the internal code). rpc_http.rs:3436-3437
should say so. The comment in net.rs:4787 gives the wrong reason ("EVENT__HAVE_INET_PTON is 0"); that is outside this
commit.

**N6. Panics on network input: none found.** I traced every index and arithmetic operation on the request path:
- `b[...]` reads stay inside NUL-terminated copies, and `at()` covers reads past `eos`;
- `drain(..n)` always has `n <= len`;
- `usize::MAX - body_size` and `body_size + ntoread` are guarded as in C;
- `headers_size` uses `wrapping_add`, as `size_t` does;
- the strtoll and `%d` accumulators are u128 clamped at 2^63, so they cannot overflow;
- `parse_port` is bounded to 65535 before each multiply;
- the reason table is guarded by `klass` and `subcode`.

Panics are reachable only by internal misuse:
- `evhttp_parse_request_line` with `len > line.len()` (1519);
- `DAYS[tm_wday]` and `MONTHS[tm_mon]` with an out-of-range `Tm` (387-389; UB in C);
- the `debug_assert` in `evhttp_make_header` (979).

**N7. Resource use, for S2.**
- The limits are unbounded, as in C: `MAX_HEADERS_SIZE = usize::MAX`, and the body limit is `u64::MAX` (S1).
  Transmission never sets either.
- `evbuffer_readln_crlf` rescans from offset 0 on every call (rpc_http.rs:434), as `evbuffer_search_eol` does.
- `Vec::drain(..k)` from the front moves the rest of the buffer (rpc_http.rs:472, 1241, 1410). `evbuffer_drain` does
  not. Many small chunks over a large buffered tail are therefore O(n^2) in bytes moved.

S2 should call the parser after each bounded socket read (as `bufferevent` does), or keep a read offset or VecDeque,
so the buffer stays small.

**N8. Tests are faithful and strong.**
- `test_evbuffer_readln` EOL_CRLF matches regress_buffer.c 1430-1458: same data, same order, the trailing "x".
- `test_evutil_date_rfc1123` matches regress_util.c 1504-1561, including the datelen-8 case and all 19 rows.
- `http_bad_header_test` matches regress_http.c 2402-2416.
- `http_parse_uri_test`: all 22 `URI_PARSE` strings and all BAD/NCF strings are present, run in both conformant
  and NONCONFORMANT modes.
- `http_multi_line_header` is line for line.

The golden test is deterministic: the Date is masked, every case ends in a close, and the HEAD case sends no body so
no RST can hide the reply. It compares the codec, the live evhttp server and the fixed bytes three ways, so a change
to the head order, the header set, Content-Length or the page bytes fails it.
