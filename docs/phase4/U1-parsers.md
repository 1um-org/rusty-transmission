# Phase 4 U1: parser differential test (Rust port vs upstream C++)

Tool input for the Phase 4 coordinator. Checked 2026-11-15, branch `port`, aarch64 Docker. Result in one line: **no class-A bug (translation error) found** in benc, JSON, torrent metainfo or magnet parsing and serialisation; two difference classes against the stock reference binary, both explained (class B and class C); plus debug-profile-only assertions.

## How to run

```
scripts/difftest-parsers.sh [--count N] [--seed S] [--no-build]
```

Default: 3000 mutants per mode, seed 20261115. Whole run (builds included) takes a few minutes; the run phase is about 2.5 minutes (metainfo and magnet run one process per input). Output: `ci-logs/difftest-parsers-p4.log` (summary table, then the first 3 examples of each difference class, then the Rust debug-profile section). Generated corpus and outputs live under `target/difftest/` (corpus, `out/<mode>.{cpp,cppnofma,rs,rsdbg}.out` and `.stderr`), never committed.

Pieces:

| File | Role |
| --- | --- |
| `tools/difftest/cpp/driver.cc`, `tools/difftest/cpp/build.sh` | C++ driver, built in `rusty-transmission/reference:4.1.4` with the U0 recipe against `/opt/transmission-build`. `NOFMA=1` also rebuilds `variant-json.cc` with `-ffp-contract=off` and links it ahead of `libtransmission.a`, giving `cpp-driver-nofma`. |
| `tools/difftest/src/main.rs` (crate `difftest`, bin `difftest`) | Rust driver on the `libtransmission` crate, same record format. Panics are caught and reported as `STATUS PANIC` + `PANICMSG`. |
| `tools/difftest/gen_corpus.py` | Deterministic corpus generator (`--count`, `--seed`, `--out`). |
| `tools/difftest/run_driver.py` | Runs a driver over one corpus directory in batches; an input that kills the driver (signal, exit, timeout) becomes a `STATUS CRASH` record and the run resumes. |
| `tools/difftest/compare.py` | Compares outputs, buckets differences into classes, writes the log. |
| `tools/difftest/repro/` | Minimal inputs for the difference classes below. |

Modes: `benc` and `json` parse with `tr_variant_serde` and print a canonical typed dump (type tag, int, double bit pattern, strings as hex, dict keys sorted by bytes), the end offset, the re-serialised benc, pretty JSON and compact JSON, and whether an `inplace()` parse gives the same tree; failures print `STATUS ERR`, `ERRCODE`, `ERRMSG` (message compared separately). `metainfo` (`tr_torrent_metainfo::parse_benc`) prints name, v1 hash, hash strings, trackers (tier, announce, scrape), webseeds, magnet, v1/v2 flags, info dict offset and size, piece size/count, total size, block count, an FNV-1a fingerprint of all piece hashes, every file (size, path), comment, creator, source, creation date, private flag. `magnet` (`tr_magnet_metainfo::parseMagnet`) prints hash, hash strings, name, trackers, webseeds and the regenerated magnet. Text fields are byte-escaped identically on both sides. Logging goes to stderr (the drivers keep records on a private copy of fd 1).

Comparison configuration: the reference is built `RelWithDebInfo` with `-DNDEBUG` (checked in `CMakeCache.txt`), so `TR_ASSERT` is off. The Rust **release** profile (`debug_assertions` off, no overflow checks) is the one compared with C++. The Rust debug profile is run as well and listed separately.

## Corpus (default run)

| Mode | Seeds and hand-written | Mutants requested | Unique inputs |
| --- | --- | --- | --- |
| benc | 269: 38 literals extracted from `benc-test.cc`, `json-test.cc`, `variant-test.cc`; 100 hand-written; 105 nested-depth cases (1 to 5000); the 26 `.torrent` files | 3000 (half bytes, half structure-aware) | 2531 |
| json | 304: 41 extracted literals; 179 hand-written (ints beyond int32/int64/uint64, floats and exponents, -0, 1e400, surrogates and lone surrogates, invalid and overlong UTF-8, BOMs, UTF-16/32 input, duplicate keys, comments, trailing commas, garbage); 84 nested | 3000 (bytes and token swaps) | 2590 |
| metainfo | 158: the 26 upstream `.torrent` files and 132 hand-built torrents (v1, v2, hybrid, bad piece length and pieces, path edge cases such as `..`, empty and non-UTF-8 components, announce and url-list variants, private, dates) | 3000 (a quarter bytes, three quarters structure-aware on decoded benc) | 2579 |
| magnet | 90: the upstream `.magnet` file and 89 hand-written (hex and base32 hashes, `btmh`, both, wrong lengths, `dn` percent-encoding and bad escapes, multiple and numbered `tr`, `ws`, junk) | 3000 (bytes and parameter-level) | 2492 |

Mutations are bit flips, byte replace/insert/delete, truncation, range duplication, splice of two seeds, digit tweaks (boundary values), JSON token swaps, and for benc/metainfo tree edits (change ints to boundary values, drop/rename/add the well-known keys, retype values). Duplicates are removed, hence fewer unique inputs than seeds plus mutants.

## Results (default run, stock reference vs Rust release)

| Mode | Inputs | Agree | Differ | Rust crashes or hangs | Rust panics | C++ crashes |
| --- | --- | --- | --- | --- | --- | --- |
| benc | 2531 | 2531 | 0 | 0 | 0 | 0 |
| json | 2590 | 2578 | 12 | 0 | 8 | 8 |
| metainfo | 2579 | 2579 | 0 | 0 | 0 | 0 |
| magnet | 2492 | 2492 | 0 | 0 | 0 | 0 |

Against the reference with `variant-json.cc` rebuilt `-ffp-contract=off`: json 2582 agree, 8 differ (only the class-B inputs below); the other modes are unchanged.

Outcome mix (C++ side, so the corpus is not trivially all-errors): benc 953 OK / 1578 ERR, json 760 / 1822, metainfo 643 / 1936, magnet 739 / 1753. Error messages, error codes and end offsets match on every input.

Extra exploration (not the committed default): `--count 40000 --seed 11` (benc 24727, json 25950, metainfo 28958, magnet 25404 inputs, batch mode, log `ci-logs/difftest-parsers-p4-count40000.log`): the same two classes only (json: 53 write_real, 30 FMA), zero differences in benc, metainfo, magnet, no Rust crash or hang. Also `--count 15000 --seed 7`: same.

## Difference classes

| Class | Count (default / 40000-run) | Example repro | Cause | DEV row | User-visible |
| --- | --- | --- | --- | --- | --- |
| A (Rust bug) | 0 / 0 | none | none found | n/a | n/a |
| B: huge double, benc output | 8 / 53 (C++ aborts, Rust panics) | `tools/difftest/repro/json-write-real-overflow.json` (`1e100`) | `BencWriter::write_real` formats `{:f}` into a 64-byte stack buffer; any double of about 1e57 or more overflows it. C++: stack buffer overflow (SIGABRT or SIGBUS here). Rust: bounded `format_to_n` and an explicit `assert!` panic. Documented upstream defect UB-variant_benc-001 (`UPSTREAM_BUGS.md`). | `variant_benc.005` (replaced-library, fmt) | Yes, in kind: only for a variant holding a double of at least 1e57 that is serialised to benc; the C++ result is undefined behaviour, the Rust result a controlled panic (process abort in the daemon). |
| C: reference-build artefact (floating-point contraction) | 4 / 30 (json, double values differ by 1 ULP) | `tools/difftest/repro/json-fma-double-rounding.json` (`123456789.123456789`; also `123456789012345678901234567890`) | RapidJSON's non-full-precision number parser accumulates `d = d * 10.0 + digit`. GCC on aarch64 contracts that into a fused multiply-add, so the reference binary rounds differently. The Rust shim port (`shim/rapidjson.rs`, line-by-line port) and the same C++ rebuilt with `-ffp-contract=off` agree (verified; also what x86-64 GCC does by default). Not a translation error. | none (port is faithful; shim rows `variant_json.002`, `.003`, `.007`, `.008` already describe the replacement) | Only as a 1 ULP difference in a parsed 18+ significant-digit JSON number between an aarch64-FMA C++ build and Rust or x86-64 C++. Dumps, benc and JSON output of those inputs differ accordingly. |
| D: Rust debug profile only (not a difference with the C++ reference) | 15 json + 27 metainfo (default); 104 json + 374 metainfo (40000-run), all aborts | `tools/difftest/repro/json-empty-key-debug-assert.json` (`{"":1}`), `json-dup-key-debug-assert.json` (`{"a":1,"a":2}`), `metainfo-piece-length-1-debug-assert.torrent` | `TR_ASSERT` is active when `debug_assertions` is on (as in an upstream debug build). Faithfully translated upstream asserts fire: `variant_json.rs:399` (empty key), `variant_json.rs:351` (duplicate key), `block_info.rs:354` (`piece_size_in == 0 \|\| piece_size_in >= BlockSize`, hit by a torrent with piece length 1 to 16383). All are compiled out in the reference (`-DNDEBUG`) and in Rust release. | none (asserts are the faithful translation) | Only in debug builds (default `cargo build`, CI): a crafted JSON or `.torrent` aborts the process; the same would abort an upstream debug build. Release agrees with C++. |

Not a difference class, but a harness-relevant upstream behaviour: the order of trackers inside one announce tier follows `tr_interned_string::compare`, which compares quark numbers, i.e. the interning history of the process. C++ and Rust agree on it, but it makes records depend on which inputs were parsed earlier in the same process. The metainfo and magnet modes therefore run one process per input (batch 1) so the comparison is history-independent.

Harness artefacts found and fixed while building (class C in the task sense, all closed): libtransmission log lines on stdout polluting the records (records now use a private copy of fd 1); Rust debug assertions compared against a `-DNDEBUG` reference (Rust release is now the compared profile, debug reported separately); quark-history dependence of tracker order across batches (batch 1).

## Open items for the coordinator

- No translation bug to fix. The class-B panic is by design (RULEBOOK 3.1, `UB-variant_benc-001`); decide whether the daemon should avoid the panic instead (for example by clamping what is stored) in a later phase; nothing was changed here.
- Class D is expected behaviour of assert-enabled builds; CI runs tests in debug, so a debug-assert on an untrusted file would surface as a test or daemon abort, not as wrong data.
- Not covered by U1: `tr_torrent_metainfo` accessors beyond those listed (for example `torrent_file()` names, `piece_loc`), `parse_torrent_file` (file I/O), and the serde `to_file`/`parse_file` paths.
