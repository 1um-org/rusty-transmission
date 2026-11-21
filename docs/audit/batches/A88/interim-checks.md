# A88 interim checks (RW-19 stages, G0 + ASan)

Logs are under `ci-logs/` (names below). G0 counts are passed/failed/ignored summed over all test binaries.

## i1: head 8405d218
- G0: 1707/0/12 vs base ci-A86s2 1695. Missing test names: 0. Log `ci-A88i1.log` (+ `.rc`, `.load`).
- ASan: 10 groups, rc 0. Log `asan-A88i1.log` (+ `.rc`, `.load`).
- Load (1-minute, start -> end): G0 16.72 -> 34.28; ASan 18.31 -> 34.68.

## i2: head 9b49b8e5 (rebased on B83)
- G0: 1730/0/12 vs base ci-B83L 1718. Missing: 0. 3 unresolved names are interleaved output lines (two test processes writing at once), not tests. Log `ci-A88i2.log` (+ `.rc`).
- ASan: 11 groups, rc 0. Log `asan-A88i2.log` (+ `.rc`).
- Load: G0 20.99 (19.95 a minute before) -> 10.54; ASan 13.10 -> 12.04. Figures in `A88i2-load.txt`.

## i3: head d112ba63
- G0: 1730/0/12. Log `ci-A88i3.log` (+ `.rc`).
  - 5 MISSING names are the tr-openssl-sys link test names: their "Running tests/link.rs" header was split by interleaved output. The tests are present and ok at `ci-A88i3.log` lines ~1943-1947.
  - 4 unresolved names are interleaved output lines.
- First try died in the build step (`ci-A88i3-try1.log`, kept). FINDING: it passed on the retry, so it is not counted as a pass of try 1.
  - Error: `failed to build archive at /w/target/linux/debug/build/utils/4d6e9ba101d257ee/out/libutils-4d6e9ba101d257ee.rlib: failed to open object file .../utils-4d6e9ba101d257ee.7droc6m775mzykk7xqoad8thc.1l75xy8.rcgu.o: No such file or directory`. The missing file is a codegen-unit object of the `utils` crate's build-script library, in the shared container target dir `/w/target/linux`; rustc created it and then could not reopen it for archiving.
  - Cause (inferred from the log; the log shows no second process): another cargo build writing into the same target dir at the same time cleaned or replaced that intermediate (the same class of race scripts/asan.sh documents at its "No such file" comment, where parallel cargo calls relink files other processes use).
  - Home: HK unit for the gate script: `scripts/ci.sh` (and the cell gate procedure) should hold one lock per target dir, or the COORD must not start a second build in the same `/w/target/linux` while a gate runs. Until then the retry rule applies: the failure is recorded as a finding, not as a pass.
- ASan: rc 123 only by the ip_cache allow-row line key: `docs/audit/asan-allow.txt` row BUG-75-unrun still said `ip_cache.rs:498`, and RW-19 S5 moved the leak site (`tr_ip_cache::new`) to line 499. Failing output kept as `asan-fail-ip_cache-20261121T033317Z.txt`. Fixed in commit "A88: asan-allow BUG-75-unrun row follows ip_cache.rs line move (RW-19 S5)"; re-run of the ip_cache group: `asan-A88-ipcache.log`, rc 0 (`.rc`), result "LEAK-EXIT+LEAK(rust-project)" allowed. Log `asan-A88i3.log` (+ `.rc`).
- Load: G0 3.53 -> 3.49; ASan 3.08 -> 7.41. Figures in `A88i3-load.txt`.
