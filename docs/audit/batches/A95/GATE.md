# A95 gate (COORD 95; RW-19b wave 2 + BUG-88 + BUG-92)

Gated head (code): **56aa9951** on branch A95-gate = A95-RW (e0d5c7b0..25d12699, 33 commits) rebased with `--onto` onto track B's gated B95g tip bef0bea9 (code f66788dc; `git diff --stat f66788dc bef0bea9 -- crates scripts tools vendor Cargo.toml Cargo.lock` empty). Code diff after the rebase is identical to the reviewed diff e0d5c7b0..A95-RW (line numbers aside). session.rs: one hunk at 5168 (S7d/BUG-92), clear of B94/B95 ranges. Base for comparisons: B95g2 (B95's gate) and, where B95 has no run, B94/C90.
Pre-checks at 56aa9951: fmt rc 0, devcheck rc 0, `cargo check --workspace --tests` rc 0, count-unsafe rc 0. Two runners, two worktrees (A95-gate, A95-gate2 at the same tree), one build per target dir. Load lines: ci-logs/A95g-load.txt, ci-logs/A95g2-load.txt.

| Gate | Result | Log | Base | Load start/end |
|---|---|---|---|---|
| G0 `scripts/ci.sh` | rc 0, CI PASSED, 2153 passed / 0 failed / 13 ignored summed over all `test result:` lines (+19 = the 19 new tests: BUG-88 1, G30, G15, G24a/k/h, G24c/f/g, G36/G36b, G24e, G7e-a..e, B92a/B92b) | ci-logs/ci-A95g.log, .rc | B95g2 2134/0/13 | 11.90 / 2.80 |
| test-names | base 2147, new 2166, literal missing 1 = `tr-crcany-sys/link crc32c_check_value`: parse artefact (cargo interleaved a `Running tr-dht-sys` header; the test is `ok` in both logs, link.rs "1 passed"); real missing 0. NOT-OK lines the same 3 unresolved as before | ci-logs/test-names-A95g.log | B95g2 | - |
| Unsafe (count-unsafe, path split) | 1948 = production 1190 + tests 758 vs 1813 = 1160 + 653: production **+30**, tests +105 | ci-logs/count-unsafe-A95g.log | B95g2 | - |
| Full ASan `scripts/asan.sh test` | rc 0, 204 groups vs 203; every existing group same name/rc/class; new group tests::bug88_regress `LEAK-EXIT+LEAK(harness)` (the accepted harness class, 101 base groups have it); no new leak in any new test | ci-logs/asan-A95g-full.log, .rc | asan-B95g2-full.log | 2.46 / 4.94 |
| Miri `MIRI_ONLY=rw19b_miri scripts/miri.sh rw18_regress` | 4/4 clean (re-run); **first run: finding F1** | ci-logs/miri-A95g-rw19b.log, -run1.log | A92 4/4 | 18.16 (re-run 13.92) |
| Hang loops rw10 + rw13a | 60 serial + 30 parallel: 90/90 rc 0, 0 hangs | ci-logs/hang-A95g.log | - | 19.37 / 3.23 |
| GPe `scripts/difftest-peer.sh` | rc 0, byte-identical to gpe-B94.log | ci-logs/gpe-A95g.log | B94 | 3.36 / 16.83 |
| GRPC `scripts/rpc-diff.sh` (BUILD=1, full) | 2944 requests, 2701 identical, 243 differing, 29 classes; same 243 rows, 0 new, 0 changed; 4 rows differ only in seconds_active (timing) | ci-logs/grpc-A95g.log, grpc-A95g-results.json | C90g 2701/243 | 17.25 / 3.77 |
| GS (52 swarm scenarios) | 52/52 PASS, status/rounds identical to gs-B94-summary.log | ci-logs/gs-A95g-summary.log, swarm-A95g-*.log | B94 | 5.16 / 27.21 |

## Unsafe per stage (production, measured; booked in brackets; OWNER D-19045, D-19050)
S5 +3 (+4), S6 +5 (+3..+6; incl. set_metainfo restored as raw receiver, D-10103), S7a +1 (+2), S7b +5 (+6), S7c +4 (+4), S7d +6 (+6; BUG-92 +0), S7e +6 (+7, E1), BUG-88 0. Total +30 (1164 -> 1194 on C90g; 1160 -> 1190 on B95g2).

## Findings
- F1 Miri first run: `rw19b_miri_alt_mediator_reenters` did not build (E0425/E0433 in uns23_gzip_parity.rs: tr_libdeflate_sys symbols not found); passed 4/4 on re-run. A build-race class failure (missing objects/symbols, passes on retry): home **HK-29** (D-19043). Evidence ci-logs/miri-A95g-rw19b-run1.log, miri-A95g-rw19b-run1-mediator-out.txt.
- F2 test-names literal missing 1 (artefact above); home: scripts/test-names.py header parsing (HK-29 neighbour; for the OWNER to home).
- GS ended at load 27.21 (no failure, no timeout).
- Rule slips (user list): gate runner 95-G2 removed build output target/linux-nightly/miri-results.tsv with a relative-path `rm -f`; workers 95-S7a and 95-RS7d each ran one `for` shell loop (not refused).
