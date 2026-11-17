# A11 BUG-43c: DHT data files

## What changed
- crates/libtransmission/src/tr_dht.rs:1176: id TTL uses `t.checked_add(IdTtl)`; an overflow counts as expired (DHT-UDP-B5). DEV tr_dht.022.
- tr_dht.rs:1281: read_until error is logged with the filename and ends the file (DHT-UDP-B7). DEV tr_dht.024.
- tr_dht.rs:1296-1330: split also on 0x0B (DHT-UDP-B6); port is `Option<u16>`, missing or overflowing port skips the node with a warning (UB-tr_dht-002). DEV tr_dht.023 (supersedes the port rule of tr_dht.020).
- crates/libtransmission/src/tests/dht_test.rs:1338: bootstrap file written with `std::fs::write(..).unwrap()` (DHT-UDP-B14). DEV dht_test.010.
- dht_test.rs:1147, 1163: new tests `loadsStateFromStateFileOverflowingIdTimestamp`, `skipsBadBootstrapPorts`. DEV dht_test.011, dht_test.012.

## Rows / records
DEVIATIONS.md: tr_dht.022-024, dht_test.010-012. UPSTREAM_BUGS.md: UB-tr_dht-002. DECISIONS.md: D-1704.

## Evidence
- Before (unfixed tr_dht.rs): ci-logs/gr-A11-BUG-43c-before.log: both new tests FAILED (overflow panic at tr_dht.rs:1176; port 65535 vs 6881). 12 passed, 2 failed.
- After: ci-logs/gr-A11-BUG-43c-after.log: 14 passed, 0 failed (includes both new tests).
- clippy -D warnings: rc 0 (ci-logs/clippy-A11-BUG-43c.log). fmt --check: rc 0 (ci-logs/fmt-A11-BUG-43c.rc).
- devcheck: 0 findings (ci-logs/devcheck-A11-BUG-43c.log).

## Not covered
- DHT-UDP-B7 (read-error log) has no test: the file is read by the parser directly, with no injectable reader.

## Unsafe counts (grep -c unsafe)
- tr_dht.rs: 65 before, 65 after
- tests/dht_test.rs: 11 before, 11 after
