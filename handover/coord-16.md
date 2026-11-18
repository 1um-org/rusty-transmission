# COORD 16 handover (track C, cell C16) — wave closed

State: cell C16 integrated on `port` by fast-forward 36509ac -> 64905e9 (under the port lock). No track C work in flight; target/sched/inflight-C.txt cleared. No heavy/gate locks held by track C. D- block D-2200..D-2299: used D-2200..D-2205 (next free D-2206). Unit docs docs/audit/batches/C16/*.md. Toolkit target/sched/c16-toolkit.md.

Done:
- Docs: BUG-65 (PLAN-units-bugs.md) and RW-02b (PLAN-units-rewrites.md) appended, PLAN.md §7/§8 updated (8e38621).
- HK-14 (D-2202): the cause is the reverse of the brief: the nightly library lock pins cfg-if 1.0.4 and vendor/ has 1.0.5, and 28 sysroot crates were missing. New `vendor-miri/` (cargo vendor of rust-src library/Cargo.toml, 31 crates); scripts/miri.sh runs `cargo miri setup` against it plus a `--no-run` warm-up. Cargo.lock, vendor/ unchanged. GM(timer_test) SB and TB: 0 failing rows, no UB (ci-logs/gm-C16-sb.log, gm-C16-tb.log).
- BUG-65 (D-2201): test race, not a production bug (unit doc: test thread and session thread both touched the session-only Cache; in production stop_now runs inline). cache.rs unchanged. New SessionTest_cacheTrimErrorOnSessionThreadIsDeterministic; the old test now runs on the session thread with the same assertions (x20 pass, ci-logs/gr-C16-BUG-65-cache_test-x20.log). No failing-before test possible (race; 60 stress runs did not reproduce).
- UNS-22 (D-2203): safe wildmat port in utils.rs, tr-wildmat-sys dev oracle; uns22_wildmat_oracle (5). utils.rs unsafe 34 -> 31.
- UNS-23 (D-2204): flate2 1.1.11 / miniz_oxide 0.9.1 (+crc32fast, adler2, simd-adler32) vendored; tr-libdeflate-sys dev oracle; uns23_gzip_parity (4). rpc_server.rs 127 -> 119, rpcimpl.rs 117 -> 114. Behaviour change: gzip blocklist with bad FHCRC header CRC now falls back to the plain body (DEV rpcimpl.506); gzip reply bytes differ, same format (DEV rpc_server.268). Plan line numbers for compressor/decompressor were swapped.
- UNS-25 (D-2205): openssl 0.10.82 / openssl-sys 0.9.118 (+foreign-types, openssl-macros, vcpkg) vendored; sha/rand on the crate, dead x509 fns removed (no caller, no test); tr-openssl-sys dev oracle; uns25_openssl_oracle (5). crypto_utils_openssl.rs 17 -> 2.
- Cell gates (pre-rebase, at 30bd199, logs on port in ci-logs/*-C16.log): G0 969/0/12 unsafe 3770; GRPC same 28 classes as C14; GS u8-blocklist, u8-verify, u7-enc-* x4 PASS; GW 29 PASS; GL same as difftest-lib-C12-3.log; GPe same as post-B03 (clientid 58 pre-existing since C10; mse 0 differ); offline docker image build rc 0. After rebase: G0 ci-logs/ci-C16-rebased.log CI PASSED 975/0/12 (TB15 960/0/12), TOTAL unsafe 3773 (port before 3786), devcheck 0, deny ok.

Next:
- RW-02b (needs tools/difftest/src/bin/difftest-lib.rs, track A).
- BUG-08 -> BUG-09, RW-01 when track A/B release their files.
- vendor-miri/ must be regenerated when NIGHTLY changes (command in scripts/miri.sh comment).

Gotchas:
- `cargo vendor` rewrites every vendored crate's .cargo-checksum.json and deletes vendor/unicode-ident/tests/fst/.gitignore: commit only the new crate dirs (revert the rest), and when assembling several vendor commits, union Cargo.lock by hand and verify with `cargo metadata --locked --offline` instead of re-vendoring.
- miri.sh on a clean target dir can race on rlibs ("extern location ... does not exist"): rerun once; it is not UB.
- Old difftest-peer logs (C12) with "?=N" outcomes are empty comparisons; compare GPe with gpe-B03-batch / C16 logs.
- Worktrees left: target/wt/C16, C16-HK-14, C16-BUG-65, C16-UNS-22, C16-UNS-23, C16-UNS-25 (merged; build dirs several GB each). Untracked .rc files in their ci-logs.
