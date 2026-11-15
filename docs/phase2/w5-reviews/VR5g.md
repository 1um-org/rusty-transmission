# VR5g: verification of RF5g-1 (09d0ef3) against D-124, with evidence

Role R. Read `git diff bb66c63 09d0ef3` (rpc_server.rs, rpcimpl.rs, DEVIATIONS.md). Evidence under the D-104 lock, foreground, released. No file edited except this report and ci-logs/*-p2w5-5g-final.log. No sub-agent.

## Verdicts

| File | Verdict | Wrong-behaviour | Rule-violation | Cosmetic |
|---|---|---|---|---|
| crates/libtransmission/src/rpc_server.rs | SIGN-OFF | 0 | 0 | 0 |
| crates/libtransmission/src/rpcimpl.rs (libdeflate include) | SIGN-OFF | 0 | 0 | 0 |
| DEVIATIONS.md (rpc_server rows) | SIGN-OFF | 0 | 0 | 0 |

## D-124 checks

- Marker stream: md5 of the extracted `//|`/`//@` lines is equal at bb66c63 and 09d0ef3 (rpc_server.rs 2b40fdf9..., rpcimpl.rs 7491181d...). Only translation lines changed; line-check 141 OK, 0 non-OK.
- R5g-1 items 1-7 applied as listed (tags `already imported`, `use libc;`, anonymous-namespace tag text, wrapping ops, hoisted unsafe with its own SAFETY line, use placement, `sv!`). libdeflate: `use tr_libdeflate_sys::*;` after the include in both files, qualifiers dropped; builds with no unused-import warning.
- R5g-2: handle_rpc passes `server_mut`; SAFETY notes rewritten per site (count-unsafe MISSING 0); `_WIN32` branch kept as `//|` under the block tag, DEV .154 kept with a CORRECTION row (no withdrawal); fmt sites tagged `[deviation: rpc_server.151]` and row .151 locators extended (13 sites); .156 text corrected; HTTP constants used.
- R4.7 (C1): classes-ctors.md:322 item 34 (field read in the destructor body triggers reverse field order plus `// [gap: drop order]`) matches rpc_server.rs:634-652: tag on the struct (:634); fields in exact reverse of the C++ member order (start_retry_counter, login_attempts_, session, httpd, start_retry_timer, bind_address_, web_client_dir_, whitelist_, host_whitelist_, settings_, compressor; the `*_c_` buffers first per BF5g); the constructor literal follows. Upstream's destructor runs stop_server(this), which reads those members. Reading accepted.
- DEV: every row id of bb66c63 present at 09d0ef3 (diff shows only locator/text edits, plus the added CORRECTION .154); locators of touched rows re-derived and consistent with the shifted lines (spot-checked .011, .104, .151, .250, .251).

## Open items

None.

## Evidence

- ci-logs/ci-run-p2w5-5g-final.log: fmt rc=0; build --workspace --all-targets Finished; clippy -D warnings Finished (only pre-existing manifest warnings); line-check 141 OK / 0 non-OK; count-unsafe and count-stubs.
- ci-logs/cargo-test-p2w5-5g-final.log: `timeout 1500 cargo test --workspace -- --test-threads=1` rc=0: 618 passed / 0 failed / 9 ignored.
- ci-logs/pass-compare-p2w5-5g-final.log: 43 test .cc files: 442 expected / 441 passed / 0 failed / 1 missing (`TorrentsPieceSpanTest.exposesFilePieceSpan`, D-110) / 7 extra.
- scripts/count-unsafe.sh: MISSING 0; unsafe=3627 SAFETY=3620.
- scripts/count-stubs.sh: stub files=0, forward-stub items=0; lib.rs has no `stubs/` entry.

## Summary

RF5g-1 applies every D-124 item correctly and minimally; 0 open items; evidence at target.
