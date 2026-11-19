# RS-16 fixer note (B67-TS)

Done:
- scripts/asan.sh doc test uses `$tgt`; scripts/disk-compat.sh dead `cleanup()` removed; scripts/swarm.sh compose base array and service list each written once; scripts/difftest-parsers.sh `bs()` defined once; scripts/rpc-diff.sh one `mkd` docker-create function.
- tr-libnatpmp-sys build.rs: each define listed once (cc and bindgen); tr-wildmat-sys, tr-crcany-sys build.rs: one-element loops replaced by direct calls.
- tools/line-check/tests/cli.rs: `line_check` takes `&Path`.

Skipped: docs/audit/batches/B67/RS-16-skipped.md (UNS-20 rest skipped: 3 dup2 and 6 trait-forced `unsafe fn` unchanged).

Unsafe: crates unchanged (count-unsafe total 2045 before and after); tools/ by grep: dup2 3 -> 3, lib_dht.rs `unsafe fn` 6 -> 6. Removed 0, moved 0.

Tests: `cargo test -p line-check` 15 + 10 passed (ci-logs/gr-B67-RS16-checks.log); fmt ok; clippy -D warnings ok on the 3 sys crates and line-check. Golden: ci-logs/gr-B67-RS16-sys-golden.log (bindings.rs cmp identical for natpmp, wildmat, crcany; 293 cc/build-script lines identical, -cc-before/-after.txt). No Rust under //| lines touched (`//|`/`//@` check: none of the changed files has them).

Verified by (cell gate): bash -n (all 5 scripts, ci-logs/gr-B67-RS16-shell.log; swarm.sh no-arg usage rc 2, difftest-parsers.sh bad-arg rc 2); G0 (sys build scripts, line-check tests); GP (difftest-parsers.sh); GS (swarm.sh); GK (disk-compat.sh); GRPC (rpc-diff.sh); GA smoke (asan.sh).
