# B03 BUG-20: blocklist gzip bomb and allocation checks (A05-B5, A05-B9)

## What changed
- `crates/libtransmission/src/rpcimpl.rs`
  - new `pub fn blocklist_decompress(body) -> Result<Vec<u8>, ()>` (about line 418): the gzip loop of `onBlocklistFetched` moved here so it is testable. The decompressor is allocated once (was once per iteration). Output is capped by `const BLOCKLIST_MAX_DECOMPRESSED_SIZE` (line 417, 256 MiB): on INSUFFICIENT_SPACE at the cap, and on BAD_DATA with a body above the cap, it returns Err.
  - `onBlocklistFetched` (about line 2810): calls the helper; on Err it sends SYSTEM_ERROR "blocklist too large".
- `crates/libtransmission/src/rpc_server.rs`
  - `send_simple_response` (about 1018): evbuffer_new null returns early.
  - `make_response` (about 1095): evbuffer_new null returns null; a null libdeflate compressor means never gzip (about 1113); a failed `evbuffer_reserve_space` (iov_base null) falls back to `evbuffer_add` (about 1129, inside the existing unsafe block).
  - `start_server` (about 2054): evhttp_new null returns without starting.
- `crates/libtransmission/src/tests/rpc_test.rs`: four GR tests (below); fixtures in `crates/libtransmission/src/tests/fixtures/`.

## Cap value
256 MiB. Real blocklists are a few MiB (the largest public lists are tens of MiB). 256 MiB leaves a margin of about 10x or more. A 1 MiB gzip bomb of zeros expands to about 1 GiB (deflate ratio about 1032:1), so the cap bounds the allocation at 256 MiB. The fixture `blocklist_bomb_256mib_plus1.gz` is 260 KiB.

## Tests (GR)
- `tests::rpc_test::blocklist_gzip_bomb_over_cap_is_rejected` (new)
- `tests::rpc_test::blocklist_gzip_under_cap_round_trips` (new; 1 MiB, exercises buffer growth)
- `tests::rpc_test::blocklist_plain_body_is_passed_through` (new)
- `tests::rpc_test::RpcTest_BlocklistGzipBombRejected` (new, real path): builds a tr_rpc_idle_data and a 200 FetchResponse with the 260 KB bomb body, calls `onBlocklistFetched`, and asserts the response contains "blocklist too large" and no blocklist-size.
- Seam: `tr_rpc_idle_data` and `onBlocklistFetched` are `pub(crate)` (DEV rpcimpl.256).
- Evidence before: `ci-logs/gr-B03-BUG-20-before.log`: rpcimpl.rs and rpc_server.rs checked out from parent 56da65e (only the two pub(crate) seam words re-applied by sed so the test compiles; helper tests removed for that run since the helper does not exist there). RpcTest_BlocklistGzipBombRejected FAILED at rpc_test.rs:1776, response was `"result": "success", "blocklist-size": 0` (parent accepts the bomb).
- Evidence after: `ci-logs/gr-B03-BUG-20-after.log`: `RpcTest_BlocklistGzipBombRejected ... ok` plus the three helper tests ok; `7 passed`.
- A05-B9 (rpc_server allocation checks): no GR test. Allocation failure cannot be injected through libevent, and the null-compressor path needs a live tr_rpc_server. Recorded as untested (DEV rpc_server.252).

## G0 (`ci-logs/ci-B03-BUG-20.log`)
- Last line: `CI PASSED`
- Tests: passed 840 (836 + 4 new), failed 0, ignored 14
- count-unsafe: TOTAL 3830 (baseline 3830; net zero, so the new code adds no unsafe), MISSING 0
- devcheck: 1487 DEV rows, findings 0

## Record rows (already on branch B03-BUG-20, per D-625)
- DEVIATIONS.md: `DEV rpcimpl.255`, `DEV rpcimpl.256`, `DEV rpc_server.252`
- UPSTREAM_BUGS.md, section "Fixed in audit": UB-rpcimpl-blocklist-001
- DECISIONS.md: D-1206 (COORD assigns the final number)

## Notes
- Two `// [deviation]` tags were moved so each SAFETY note sits directly above its unsafe block (count-unsafe rule).
- `bindUnixSocket` and other rpc_server sites were not touched.
