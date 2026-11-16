# P6 Z2: `unsafe` metric, baseline vs final

Baseline: tag `port-1to1-baseline` (31c323b). Final: commit edbba99 (branch p6-i4). Both trees exported with `git archive` into the agent scratch directory; no checkout in the main tree.

Method: `scripts/count-unsafe.sh` (RULEBOOK §7; excludes `crates/*/src/shim/**` and `tr-*-sys`) for the keyword and SAFETY totals. Per module, the `unsafe` keyword count and the R10 raw-pointer proxy are computed by a script (comments and strings stripped first, same stripper as count-unsafe.sh) with three parts: **ptr** = `*mut`/`*const` occurrences, **deref** = `(*x` raw derefs, **ffi** = `libc::f(` calls plus `extern`. **proxy = ptr + deref + ffi.** Regex proxies, so treat differences of a few as noise. The script is in the agent scratch directory (`metric.py`), not committed.

## Summary

| Scope | unsafe baseline | unsafe final | change | raw-pointer proxy baseline | proxy final | change |
|---|---|---|---|---|---|---|
| Excluding `shim/` (count-unsafe scope) | 4274 | 3830 | -444 | 7459 | 7109 | -350 |
| Including `shim/` | 4370 | 3926 | -444 | 7547 | 7196 | -351 |
| `shim/` only | 96 | 96 | +0 | 88 | 87 | -1 |

count-unsafe totals (excl. shim): baseline unsafe=4274, SAFETY=4258, MISSING=0; final unsafe=3830, SAFETY=3820, MISSING=0 (scratch outputs `cu-base.txt` / `cu-final.txt`, exit 0 both).
SAFETY including shim (count-unsafe does not count shim; shim has 68 `SAFETY:` lines in both trees): baseline 4326, final 3888.

## Grown modules (must be none)

**GROWTH FOUND. The rule "no module grows" is not met.** Six files have a higher `unsafe` keyword count in final than in baseline (four are existing modules, two are new P6 regression test files):

| module | unsafe base | unsafe final | proxy base | proxy final | note |
|---|---|---|---|---|---|
| `crates/libtransmission/src/peer_io.rs` | 54 | 63 | 172 | 205 | P6 fix code (kw +9, proxy +33); not explained in this measurement |
| `crates/libtransmission/src/tests/blocklist_test.rs` | 3 | 4 | 8 | 10 | +1 kw, +2 proxy; test code |
| `crates/libtransmission/src/tests/p6_u16_regress.rs` | 0 | 2 | 0 | 2 | new P6 regression test file (base has no file) |
| `crates/libtransmission/src/tests/p6_ue_regress.rs` | 0 | 2 | 0 | 1 | new P6 regression test file (base has no file) |
| `crates/libtransmission/src/tests/session_test.rs` | 63 | 64 | 42 | 44 | +1 kw, +2 proxy; test code |
| `crates/libtransmission/src/torrent_metainfo.rs` | 53 | 54 | 72 | 72 | +1 kw, proxy flat; U-F fix (UB-torrent_metainfo-002 range check) area |

Raw-pointer proxy also rose (no keyword growth) in: `crypto_utils.rs`, `clients_test.rs`, `phase6_regress.rs`, `resume_test.rs`.

No other module grew by keyword count. Pure growth from unsafe added in new test files is recorded here, not hidden. Totals still fell because of the removals in the funnel and cleanup modules below.

## Specific modules

- **webseed.rs: unchanged** (D-607). unsafe 92 -> 92, proxy 113 -> 113. The U12 branch is not integrated.
- **file_posix.rs: unchanged** (D-608 revert of u17). unsafe 40 -> 40, proxy 70 -> 70.

## Concentrated, not removed (R10 funnel modules)

Flag rule: keyword count fell by at least 20% while the raw-pointer proxy fell by less than half of that keyword drop (`FUNNEL?(kw-only)`), or the module is named as an accessor-funnel case in `docs/phase6/R10-review.md` / D-608 (`R10-funnel`). The rule is a flag for review, not a verdict; the R10 review decides which are funnel.

| module | unsafe base->final | proxy base->final | flag |
|---|---|---|---|
| `crates/libtransmission/src/announcer_http.rs` | 51 -> 11 (-78%) | 43 -> 13 (-70%) | R10-funnel |
| `crates/libtransmission/src/bandwidth.rs` | 12 -> 7 (-42%) | 27 -> 20 (-26%) | R10-funnel |
| `crates/libtransmission/src/file_piece_map.rs` | 11 -> 5 (-55%) | 17 -> 9 (-47%) | R10-funnel |
| `crates/libtransmission/src/inout.rs` | 18 -> 5 (-72%) | 30 -> 18 (-40%) | R10-funnel |
| `crates/libtransmission/src/macro_probe_a.rs` | 1 -> 0 (-100%) | 0 -> 0 () | FUNNEL?(kw-only) |
| `crates/libtransmission/src/peer_mse.rs` | 3 -> 1 (-67%) | 11 -> 11 (+0%) | FUNNEL?(kw-only) |
| `crates/libtransmission/src/quark.rs` | 7 -> 3 (-57%) | 3 -> 3 (+0%) | FUNNEL?(kw-only) |
| `crates/libtransmission/src/session_thread.rs` | 28 -> 22 (-21%) | 67 -> 47 (-30%) | R10-funnel |
| `crates/libtransmission/src/tests/dht_test.rs` | 24 -> 11 (-54%) | 41 -> 41 (+0%) | FUNNEL?(kw-only) |
| `crates/libtransmission/src/tests/getopt_test.rs` | 4 -> 3 (-25%) | 46 -> 46 (+0%) | FUNNEL?(kw-only) |
| `crates/libtransmission/src/torrent_ctor.rs` | 14 -> 5 (-64%) | 24 -> 20 (-17%) | FUNNEL?(kw-only) |
| `crates/libtransmission/src/tr_getopt.rs` | 44 -> 4 (-91%) | 61 -> 29 (-52%) | R10-funnel |
| `crates/libtransmission/src/tr_strbuf.rs` | 11 -> 3 (-73%) | 14 -> 14 (+0%) | FUNNEL?(kw-only) |
| `crates/libtransmission/src/tr_udp.rs` | 44 -> 25 (-43%) | 56 -> 42 (-25%) | R10-funnel |
| `crates/libtransmission/src/variant_benc.rs` | 21 -> 1 (-95%) | 38 -> 20 (-47%) | FUNNEL?(kw-only) |
| `crates/libtransmission/src/variant_json.rs` | 30 -> 3 (-90%) | 51 -> 22 (-57%) | R10-funnel |
| `crates/libtransmission/src/watchdir.rs` | 3 -> 1 (-67%) | 2 -> 2 (+0%) | FUNNEL?(kw-only) |
| `crates/libtransmission/src/web_utils.rs` | 27 -> 9 (-67%) | 47 -> 44 (-6%) | FUNNEL?(kw-only) |
| `crates/utils/src/create.rs` | 16 -> 5 (-69%) | 19 -> 16 (-16%) | FUNNEL?(kw-only) |

Notes: `variant_json.rs`, `inout.rs`, `file_piece_map.rs`, `announcer_http.rs`, `tr_getopt.rs`, `tr_udp.rs`, `bandwidth.rs`, `torrent_ctor.rs`, `web_utils.rs`, `create.rs`, `tr_strbuf.rs` are the R10-named cases. `tr_strbuf.rs` shows keyword count down 73% with proxy flat, so it is funnel only. Modules with keyword-only changes and flat proxy (`peer_mse.rs`, `quark.rs`, `watchdir.rs`, `tests/dht_test.rs`, `tests/getopt_test.rs`, `macro_probe_a.rs`) were not part of the R10 review and are flagged for a look, not judged.

## Upstream markers (Z6)

Modules whose `//@ upstream:` marker exists in baseline but not in final: **0** (checked per file and per marker value; baseline 163 marker files, final 163). Every baseline marker file still exists in final with its markers. `GONE` modules: none.

LEDGER.csv notes containing `P6 refactored, 1:1 mapping dropped`: **0 rows** in LEDGER.csv (the phrase does not occur at all). DECISIONS.md naming a dropped 1:1 mapping: not applicable (no dropped marker). **Missing entries: none found for the marker check.** Note: the phrase `P6 refactored, 1:1 mapping dropped` is not used anywhere in LEDGER.csv, so if a 1:1 drop exists elsewhere it is not recorded under that wording; this measurement found no such module.

## Per-module table (changed, new or gone modules; unchanged modules are in the CSV)

| module | status | unsafe base | unsafe final | proxy base | proxy final | deref base | deref final | flag |
|---|---|---|---|---|---|---|---|---|
| `crates/daemon/src/daemon.rs` | changed | 111 | 107 | 118 | 117 | 52 | 52 |  |
| `crates/libtransmission/src/announce_list.rs` | changed | 6 | 5 | 4 | 4 | 1 | 1 |  |
| `crates/libtransmission/src/announcer.rs` | changed | 190 | 189 | 253 | 253 | 122 | 122 |  |
| `crates/libtransmission/src/announcer_http.rs` | changed | 51 | 11 | 43 | 13 | 25 | 0 | R10-funnel |
| `crates/libtransmission/src/api_compat.rs` | changed | 9 | 8 | 11 | 11 | 5 | 5 |  |
| `crates/libtransmission/src/bandwidth.rs` | changed | 12 | 7 | 27 | 20 | 13 | 4 | R10-funnel |
| `crates/libtransmission/src/clients.rs` | changed | 30 | 3 | 48 | 4 | 3 | 1 |  |
| `crates/libtransmission/src/completion.rs` | changed | 23 | 3 | 27 | 9 | 22 | 1 |  |
| `crates/libtransmission/src/crypto_utils.rs` | changed | 18 | 18 | 70 | 71 | 15 | 15 | PROXY-UP |
| `crates/libtransmission/src/crypto_utils_openssl.rs` | changed | 19 | 17 | 24 | 24 | 0 | 0 |  |
| `crates/libtransmission/src/file_piece_map.rs` | changed | 11 | 5 | 17 | 9 | 9 | 3 | R10-funnel |
| `crates/libtransmission/src/handshake.rs` | changed | 52 | 48 | 268 | 268 | 213 | 213 |  |
| `crates/libtransmission/src/inout.rs` | changed | 18 | 5 | 30 | 18 | 9 | 2 | R10-funnel |
| `crates/libtransmission/src/log.rs` | changed | 42 | 4 | 48 | 11 | 18 | 2 |  |
| `crates/libtransmission/src/macro_probe_a.rs` | changed | 1 | 0 | 0 | 0 | 0 | 0 | FUNNEL?(kw-only) |
| `crates/libtransmission/src/net.rs` | changed | 114 | 112 | 164 | 164 | 20 | 20 |  |
| `crates/libtransmission/src/peer_io.rs` | changed | 54 | 63 | 172 | 205 | 103 | 114 | GREW;PROXY-UP |
| `crates/libtransmission/src/peer_mse.rs` | changed | 3 | 1 | 11 | 11 | 0 | 0 | FUNNEL?(kw-only) |
| `crates/libtransmission/src/quark.rs` | changed | 7 | 3 | 3 | 3 | 0 | 0 | FUNNEL?(kw-only) |
| `crates/libtransmission/src/session.rs` | changed | 327 | 326 | 623 | 623 | 356 | 357 |  |
| `crates/libtransmission/src/session_thread.rs` | changed | 28 | 22 | 67 | 47 | 22 | 5 | R10-funnel |
| `crates/libtransmission/src/shim/global.rs` | changed | 5 | 5 | 1 | 0 | 0 | 0 |  |
| `crates/libtransmission/src/subprocess_posix.rs` | changed | 22 | 20 | 33 | 33 | 1 | 1 |  |
| `crates/libtransmission/src/tests/blocklist_test.rs` | changed | 3 | 4 | 8 | 10 | 3 | 4 | GREW;PROXY-UP |
| `crates/libtransmission/src/tests/clients_test.rs` | changed | 1 | 1 | 6 | 8 | 1 | 1 | PROXY-UP |
| `crates/libtransmission/src/tests/dht_test.rs` | changed | 24 | 11 | 41 | 41 | 0 | 0 | FUNNEL?(kw-only) |
| `crates/libtransmission/src/tests/getopt_test.rs` | changed | 4 | 3 | 46 | 46 | 0 | 0 | FUNNEL?(kw-only) |
| `crates/libtransmission/src/tests/p6_u16_regress.rs` | new | 0 | 2 | 0 | 2 | 0 | 0 | GREW;PROXY-UP |
| `crates/libtransmission/src/tests/p6_ue_regress.rs` | new | 0 | 2 | 0 | 1 | 0 | 0 | GREW;PROXY-UP |
| `crates/libtransmission/src/tests/phase6_regress.rs` | new | 0 | 0 | 0 | 1 | 0 | 0 | PROXY-UP |
| `crates/libtransmission/src/tests/resume_test.rs` | changed | 24 | 24 | 12 | 13 | 5 | 5 | PROXY-UP |
| `crates/libtransmission/src/tests/session_test.rs` | changed | 63 | 64 | 42 | 44 | 34 | 36 | GREW;PROXY-UP |
| `crates/libtransmission/src/torrent_ctor.rs` | changed | 14 | 5 | 24 | 20 | 4 | 0 | FUNNEL?(kw-only) |
| `crates/libtransmission/src/torrent_files.rs` | changed | 15 | 4 | 27 | 13 | 5 | 4 |  |
| `crates/libtransmission/src/torrent_metainfo.rs` | changed | 53 | 54 | 72 | 72 | 61 | 61 | GREW |
| `crates/libtransmission/src/tr_getopt.rs` | changed | 44 | 4 | 61 | 29 | 26 | 4 | R10-funnel |
| `crates/libtransmission/src/tr_lpd.rs` | changed | 49 | 23 | 105 | 55 | 29 | 19 |  |
| `crates/libtransmission/src/tr_strbuf.rs` | changed | 11 | 3 | 14 | 14 | 2 | 2 | FUNNEL?(kw-only) |
| `crates/libtransmission/src/tr_udp.rs` | changed | 44 | 25 | 56 | 42 | 18 | 7 | R10-funnel |
| `crates/libtransmission/src/utils.rs` | changed | 38 | 34 | 51 | 51 | 12 | 12 |  |
| `crates/libtransmission/src/values.rs` | changed | 12 | 0 | 6 | 0 | 1 | 0 |  |
| `crates/libtransmission/src/variant_benc.rs` | changed | 21 | 1 | 38 | 20 | 17 | 6 | FUNNEL?(kw-only) |
| `crates/libtransmission/src/variant_json.rs` | changed | 30 | 3 | 51 | 22 | 24 | 3 | R10-funnel |
| `crates/libtransmission/src/verify.rs` | changed | 31 | 5 | 38 | 6 | 28 | 2 |  |
| `crates/libtransmission/src/watchdir.rs` | changed | 3 | 1 | 2 | 2 | 0 | 0 | FUNNEL?(kw-only) |
| `crates/libtransmission/src/web.rs` | changed | 173 | 170 | 194 | 194 | 101 | 101 |  |
| `crates/libtransmission/src/web_utils.rs` | changed | 27 | 9 | 47 | 44 | 1 | 2 | FUNNEL?(kw-only) |
| `crates/utils/src/create.rs` | changed | 16 | 5 | 19 | 16 | 0 | 0 | FUNNEL?(kw-only) |
| `crates/utils/src/edit.rs` | changed | 31 | 3 | 25 | 12 | 1 | 0 |  |
| `crates/utils/src/remote.rs` | changed | 72 | 70 | 84 | 84 | 27 | 27 |  |
| `crates/utils/src/tests/p6_u18_utils.rs` | new | 0 | 0 | 0 | 0 | 0 | 0 |  |
| `crates/utils/src/tests/p6_ud_edit.rs` | new | 0 | 0 | 0 | 0 | 0 | 0 |  |

Unchanged modules (same unsafe and proxy in both trees): 150, all listed in the CSV.

## Honest notes

- The keyword count and the proxy are both text heuristics. The unsafe keyword count matches count-unsafe.sh exactly (excl. shim: 4274 and 3830).
- Keyword falls are not all removal. R10 found block-merging (U12 pattern) and accessor funnelling; this table shows the proxy next to each keyword count so the difference is visible. The proxy fell in total by 350 (excl. shim, 7459 -> 7109), about 5%, while the keyword count fell by 444 (about 10%).
- Growth in `peer_io.rs` (+9 keyword, +33 proxy) is the largest growth. It is not analysed here; a reviewer should confirm it is the new code path of the P6 fixes and not a regression.
- No file was modified except this report and the optional CSV. Scratch exports and metric scripts are outside the repo.
