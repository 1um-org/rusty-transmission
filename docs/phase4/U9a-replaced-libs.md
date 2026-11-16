# Phase 4 U9a: differential tests for the replaced libraries and the three Phase 3 behaviour fixes

Tool input for the Phase 4 coordinator. Checked 2026-11-15/16, branch `port`, aarch64 Docker. Result in one line: **two class-A defects** (fmt NaN formatting; `tr_clientForId` table search) and **one class-A-low** (tie order of a `std::sort`), all reproduced with minimal inputs; everything else agrees with the C++ 4.1.4 reference on the cases below. The three Phase 3 behaviour fixes agree with upstream.

## How to run

```
scripts/difftest-lib.sh [--count N] [--seed S] [--no-build]
```

Default: seed 20261115, about 30000 driver cases plus 1060 whole-program runs; the run phase takes about 1.5 minutes (builds extra). Log: `ci-logs/difftest-lib-p4.log` (summary tables, difference classes, first examples). Work files under `target/difftest-lib/` (cases, `out/<mode>.{cpp,rs,rsdbg}.out`, `prog-ref/`, `prog-rs/`), never committed. Rust is built with `CARGO_TARGET_DIR=/w/target/linux-u9a`. All runs use `--network none`.

| File | Role |
| --- | --- |
| `tools/difftest/cpp/driver_lib.cc`, `build_lib.sh` | C++ driver in `rusty-transmission/reference:4.1.4` against `/opt/transmission-build` (same flags as the reference, plus `-DNDEBUG`, as the reference build). `build_lib.sh` also builds `consts_session.cc` (includes upstream `session.cc` verbatim to print the compiled interval constants). |
| `tools/difftest/src/bin/difftest-lib.rs`, `src/lib_dht.rs` | Rust driver on the `libtransmission` crate, same record format; `lib_dht.rs` is the mock-libdht/mock-timer harness for the DHT bootstrap test (shared with the regression tests). Panics are caught per case (`PANIC ...`). Cargo.toml gained two dependencies (`tr-dht-sys`, `tr-libevent-sys`); the workspace `exclude` gained `tools/swarm` (it has no Cargo.toml and broke every cargo command). |
| `tools/difftest/gen_lib_cases.py`, `gen_lib_payload.py` | Deterministic case and payload generators. |
| `tools/difftest/lib-programs.sh`, `lib-curlauth.sh`, `lib-remote.sh` | Whole-program runs inside a container (C++ binaries in the reference image, Rust binaries in the dev image). |
| `tools/difftest/curlauth_server.py`, `remote_stub.py`, `timeshim.c` | Authenticating stand-in RPC server; canned RPC server for `transmission-remote` (3 data profiles); `LD_PRELOAD` shim that freezes the wall clock for `transmission-remote`. |
| `tools/difftest/compare_lib.py` | Comparison, classification, log. |
| `tools/difftest/tests/lib_regress.rs` | Regression tests for the three Phase 3 fixes (pass) and for the class-A findings (ignored until fixed). |
| `tools/difftest/repro/lib-*` | Minimal repros (below). |

Cargo gates: `cargo fmt --check` clean for the new files; `cargo clippy -p difftest --bin difftest-lib --test lib_regress -- -D warnings` clean. (`difftest-peer` from U9b still has fmt and clippy findings of its own; not touched here.)

## 1. fmt (`format!` replacement)

The real user-visible formatters live in `utils.cc` (`tr_truncd`, `tr_strpercent`, `tr_strratio`, `tr_getRatio`) and `values.h` (`Values::Memory/Storage/Speed`). There is no `tr_strlpercent`, `tr_strlsize` or `tr_strlspeed` in 4.1.4. Further fmt-heavy functions with a seam: `tr_clientForId` (11 `format_to_n` sites), `tr_address`/`tr_socket_address::display_name`.

| Test | Inputs | Agree / differ | Classes | DEV rows covered |
| --- | --- | --- | --- | --- |
| `pct`: `tr_truncd(x, 0/1/2/3/8)`, `tr_strpercent`, `tr_strratio` | 6488 doubles: 0, -0, k/1000 and rounding boundaries (4.995, 99.995, 99.9999999), 999.5/1000, 2^31 edges, 1e15 to 1e300, DBL_MAX/MIN/denorm, NaN (3 payload and sign variants), +/-inf, negatives (-1, -2 are `TR_RATIO_NA`/`INF`), random log-uniform and random bit patterns | 6485 / 3 | A (fmt NaN) | `utils.*` fmt rows (`utils.001`-`015`), `shim::fmt_locale_float` |
| `ratio`: `tr_getRatio` + `tr_strratio` | 2990 u64 pairs (0/0, n/0, 2^64-1, 999/1000, 1023/1024, random widths) | 2990 / 0 | none | same |
| `values`: `Memory`/`Storage`/`Speed` ctor from u64, i64, double (NaN, inf, 1e30, 2^64 edge), `to_string(buf,len)` with len 1..12 and 64, `to_string()`, `count()` for all 5 units | 3908 (every 1000^k/1024^k boundary: x0.98, 0.995, 99.995, 999.5, 999.95, 1000, 1023.5, 1024 and +-1) | 3908 / 0 | none | `values.001`-`004` |
| `clients`: `tr_clientForId` | 1819 peer ids: every prefix in the table with versions, Shadow/BitComet/BitSpirit/Opera/Mainline/XBT specials, random bytes, random printable, buffers of 2, 3, 6, 10, 80 | 1808 / 11 | A (equal_range) | `clients.001`-`010` (format sites agree on all non-affected ids) |
| `addr`: `tr_address::from_string`, `tr_socket_address::from_string`, `from_compact_ipv4/6`, `display_name` | 556 (IPv4/IPv6/scope/port/brackets/junk, random compact) | 556 / 0 | none | `net.001`-`018`, `023` |
| `transmission-show` | 26 upstream `.torrent` x 17 option sets (default, `-d -i -t -f -D -I -T -F -b -m -u`, `-D -F`, `-i -b`, `-f -u`, `-f -b`, `-m -t`), `TZ=UTC`; stdout, stderr, exit code | 442 / 0 | B (log prefix) | `show.101`, `show.150`-`181` |
| `transmission-create` | one local payload (single file; multi-file tree with empty file, 1 byte, exactly one 16 KiB piece, UTF-8 and space names, a dot file); piece sizes 16/32/64/1024 KiB and default, comment (empty, UTF-8), trackers, webseeds, private+source, `--anonymize` (omits date and creator, so the bytes compare directly), one run with the date (compared after removing `creation date`), `-x`, error cases (`-s 0/3/17`, bad tracker URL, missing input, no arguments), `-V`; produced `.torrent` bytes, stdout, stderr, exit code | 20 / 0 | none | `create.002`-`026` |
| `transmission-edit` | on copies of 12 torrents: `-a` (single, twice, invalid URL), `-d` (existing, nonexistent), `-r` (match, no match), `-s` (value, empty), combinations, v2 and hybrid and webseed torrents, malformed torrents, `-V`, no-op; produced files, stdout, stderr, exit code | 21 / 0 | none | `edit.004`, `251`-`267` |
| `transmission-remote` vs canned RPC server | 580 runs over 3 data profiles (typical, edge: zero, 999/1000/1023/1024, 2^40, 2^53, 2^63-1 sizes, ratios from -2 to 1e15 incl. rounding boundaries, ETAs from -2 to 100 years, 1e-9 progress; random): `-l`, `-i`, `-if`, `-ip`, `-it`, `-ic`, `-pi`, `-ids` for every torrent, `-si`, `-st`, `-lg`, `-pt`, `--blocklist-update`, `-j` variants, about 80 setters/actions (compared by the request bodies the client sends), `-a` variants, error cases; stdout, stderr, exit code, request bodies. Time frozen by `timeshim.c`; the `< Date:` header line of `-b` output is masked | 571 / 9 | A (fmt NaN, 6 runs), A-low (tie order, 3 runs) | `remote.*` (214 rows): all output formatting of `print_details`, `print_file_list`, `print_peers`, `print_trackers`, `print_session`, `print_session_stats`, `print_torrent_list`, `print_groups`, and request construction |

Class-B notes for this item:

- **Log line prefix** (all error runs of `transmission-show`/`-edit`): stderr log lines read `[timestamp] torrent-metainfo.cc:669: ...` (C++) and `[timestamp] torrent_metainfo.rs:1906: ...` (Rust). `tr_logAdd*` passes `__FILE__`/`__LINE__` (C++) and `file!()`/`line!()` (Rust, `log.rs:155`, macro mapping of the RULEBOOK; no individual DEV row). Timestamp and `<file>:<line>` are masked by the comparer; message text is identical.
- `transmission-create -x`: the short option is not recognised by either build (the date stays in the file), `--anonymize` works; both behave the same.
- Values and percentages need no further classes: all 3908 + 6485 other records agree, so the rounding rules (`{:.0Lf}`, `{:.1Lf}`, `{:.2Lf}`, `tr_truncd`) match for every tested double.
- Platform note: the reference is aarch64 (plain `char` unsigned, float-to-int saturating); on x86-64 the C++ would differ at `(int)ratio` for NaN/huge values and in `tr_clientForId` for bytes >= 0x80 (DEV `clients.011`-`013`). The comparison here is therefore against aarch64 C++.

### Class A findings

**A1. NaN is formatted as `NaN` and loses its sign.** `fmt` prints `nan` and `-nan` (sign bit set); `shim::fmt_locale_float` prints `NaN` for both.
- Repro: `tools/difftest/repro/lib-fmt-nan.pct.cases` (run `difftest-lib pct <file>` / C++ driver), and the user-visible one `tools/difftest/repro/lib-remote-zero-length-file.sh <transmission-remote>`: `transmission-remote -t 1 -f` on a torrent with a zero-length file prints `nan%` (C++) vs `NaN%` (Rust), because `print_file_list` calls `tr_strpercent(100.0 * 0 / 0)`. Real torrents with 0-byte files hit this.
- Suspected: `crates/libtransmission/src/shim/fmt.rs:201` `fmt_locale_float` (`format!("{:.*}", prec, x.abs())` yields `NaN`; the sign test excludes NaN). Upstream: `utils.cc:567` (`fmt::format("{:.0Lf}", x)` through `tr_strpercent`), `remote.cc:1417` (`strlpercent`) and `Values::to_string`. `fmt_float` (shim/fmt.rs:69) already handles NaN as fmt does.
- Regression test (ignored): `tr_strpercent_nan_prints_like_fmt` in `tools/difftest/tests/lib_regress.rs`.

**A2. `tr_clientForId` does not find clients under prefix pairs.** `Clients` (131 entries, sorted) holds the prefix pairs `-WT`/`-WT-`, `M`/`Mbrst`, `Q`/`QVOD`. With `Compare` working on truncated keys the table is not partitioned for keys such as `-WT1386-...`, so upstream `std::equal_range` (libstdc++ mid-point search) and the Rust translation (two independent `partition_point` calls) return different entries. C++: `-WT1386-` is "BitLet 1.3.8.6", `Mi'Yv7pB...` is "BitTorrent"; Rust prints the raw id (`-WT1386-`, `Mi'Yv7pB`). In the other direction, `QWEvn_P]...` is no match in C++ but "Queen Bee" in Rust. 11 of 1819 ids; all start with `-WT`, `M` or `Q`. Real peers on those clients are shown with a wrong or missing client name in the UI and in `transmission-remote -ip`. Typical ids of the form `M7-9-4--...`, `Q1-0-0--...` happen to agree.
- Repro: `tools/difftest/repro/lib-clients-equal_range.clients.cases` (3 ids).
- Suspected: `crates/libtransmission/src/clients.rs:1248` (the `equal_range` replacement; no DEV row exists for it). Upstream: `clients.cc:668`. Fix idea: port libstdc++'s `equal_range` loop literally (it is short).
- Regression test (ignored): `client_for_id_finds_bitlet_and_mainline`.

**A3-low. Row order of `transmission-remote -l` for equal `addedDate` with more than 16 torrents.** C++ `std::sort` (libstdc++ insertion sort up to 16 elements, introsort above) and Rust `sort_unstable_by` give the same order for up to 16 torrents and different orders among equal keys above that. Same set of rows and same totals (verified by sorting the lines). Order of equal keys is unspecified in C++, but deterministic with libstdc++. Sibling of DEV `show.183` (same mapping in `show.cc`, where the 26 test torrents agree).
- Repro: `tools/difftest/repro/lib-remote-list-tie-order.sh <transmission-remote>`; in the log: runs `edge.001`, `edge.139`, `edge.217` (18 torrents).
- Suspected: `crates/utils/src/remote.rs:2955` (`print_torrent_list`). Upstream: `remote.cc:1584`.
- Decision for the coordinator: fix (literal libstdc++ introsort) or document as B.

### Upstream bug candidate (not a difference)

`tr_num_parse_range("2147483647")` (and any range whose upper bound is `INT_MAX`) never terminates in both builds: `for (auto i = low; i <= high; ++i)` overflows `int` and the vector grows until the process is killed (C++ undefined behaviour; the Rust port, translated line by line, loops the same way). Repro `tools/difftest/repro/lib-range-int-max.range.cases` (hex of `2147483647`; both drivers die). Reachable through `transmission-remote -t 2147483647` style range arguments. Candidate for `UPSTREAM_BUGS.md` (not edited here); the generator excludes these inputs.

## 2. fast_float (std parsing replacement)

`num`: `tr_num_parse<T>` for int, long, long long, unsigned (all widths), `char`, `unsigned char` with bases 10, 16, 8, 2, 36 and odd bases (5, 7, 11, 35), plus `tr_num_parse<double>` (fast_float) with and without remainder. 6829 cases: signs, spaces, junk before/after, `0x` prefixes, overflow around 2^7, 2^8, 2^15, 2^16, 2^31, 2^32, 2^63, 2^64, exponents (`1e5`, `1e-400`, `1e999999999999`), `.5`, `5.`, `inf`/`nan`/`infinity` in all cases, `nan(abc)`, hex floats, 400-digit mantissas, denormals, random strings from a numeric alphabet and structured random floats. Both the value and the remainder offset are compared (the double as bit pattern).
Result: 6829 / 0. DEV rows: `utils.016` (and `utils.004`-`012` for the integer path). Also `range` (`tr_num_parse_range`, 401 cases) 401 / 0.

## 3. utfcpp

`utf8`: `tr_strv_replace_invalid` with the default and with replacement code points 0x41, 0x7FF, 0xFFFD, 0x10FFFF, 0xD800 (surrogate), 0x110000 (out of range), and `tr_strv_convert_utf8`. 5277 byte strings: valid text, overlongs (`C0 80`, `E0 80 80`, `F0 80 80 80`), surrogates (`ED A0 80`), above 10FFFF (`F4 90 ..`), 5 and 6 byte forms, truncated sequences, stray continuation bytes, NUL in the middle (output stops there), `FE`/`FF`, BOMs, random mixtures. Result: 5277 / 0. DEV: `utils.008` (shim `utf8_replace_invalid`).

## 4. wide-integer

Used once: `peer-mse.cc` (`uintwide_t<768>`, `uintwide_t<160>`, `powm`) for the MSE Diffie-Hellman exchange. Seam: `DH(private_key)`, `publicKey()`, `setPeerPublicKey()`, `secret()`.
`dh`: 137 cases (private keys: 0, 1, 2, 2^159, all ones, random; peer keys: 0, 1, 2, P, P-1, P+1, all ones, 2^767, random 96-byte values including values above the prime). Result: 137 / 0 (public key and shared secret byte-identical). DEV: `peer_mse.001`, `002`, `005`-`008`.

## 5. small and sigslot

**sigslot: no behaviour to test.** `sigslot` is not included anywhere in 4.1.4 outside `third-party/` (checked with `grep -rl sigslot upstream` and RULEBOOK `libraries.md` 5.4); there is no DEV row mentioning it.  (PLAN §2 lists "3" sigslot uses; 4.1.4 has none outside the third-party tree.)

**small seams tested** (the C++ side uses the real `small` headers):

| Seam | Test | Result | DEV rows |
| --- | --- | --- | --- |
| `SimpleObservable` iteration (small::map, key order) | `observable`: 888 random scripts of observe/emit/drop (observers added and removed between emits, order of calls compared) | 888 / 0 | `observable.001`-`005` |
| `tr_file_piece_map` edge pieces (small::set) | `fpm`: 627 file layouts (zero-size files at start, middle, end, files of exactly one piece, +-1 byte) x piece sizes 16/32/64 KiB: piece spans, byte spans, `file_span_for_piece`, `is_edge_piece` for every piece, `file_offset` | 627 / 0 | `file_piece_map.001` |
| `tr_torrent_files::primary_mime_type` (small::unordered_map, `max_element` tie-break) | `mime`: 908 file lists (random sizes, many ties, explicit tie orders) | 908 / 0 | `torrent_files.002` |
| `tr_session::Settings` preferred transports (small::max_size_unordered_set, insertion order) | `transports`: 302 JSON values (arrays, single names, mixed case, whitespace, duplicates, numbers, junk); load result and saved JSON compared | 302 / 0 | `serializer.006`, `009`, `010` |

Notes: `torrent_files.002` says upstream iterates "in hash order"; `small::unordered_map` is an `associative_vector`, i.e. insertion ordered (`third-party/small/include/small/map.hpp:73`), so the premise of the DEV text is wrong but the behaviour agrees on all 908 cases including explicit ties. Suggest correcting the DEV text.

**Rows with no observable behaviour (justification):**

| Rows | Why behaviour cannot differ |
| --- | --- |
| `variant_json.006`, `variant_benc.002` (sorted entries of a map) | Sorted by key; keys are unique, so unstable and stable sorts give the same order. Covered end to end by U1 (benc/json dumps of 2500 inputs each agree, sorted key order included). |
| `announce_list.001` (tier map) | `BTreeMap` ordered as `small::map`; tracker tier order covered by U1 metainfo and magnet modes (2579 and 2492 inputs, 0 differences). |
| `log.007` (`small::map` of counts) | Only counts messages per call site; not visible in output. |
| `peer_mgr.100` (pool by `tr_socket_address`), `peer_mgr_wishlist.001` (descending `small::set`), `peer_mgr.650`, `651`, `peer_msgs.150`, `peer_io.115` and the other `Vec` replacements | Ordered containers with the same comparison (`Reverse` for `std::greater`); upstream Phase 3 unit tests pass in both. Peer-level behaviour is exercised in the U5 swarm. |
| `cache.001`, `webseed.002`, `torrent_magnet.001`-`004`, `handshake.001`-`003`, `tr_buffer.001`, `peer_msgs.052`, `peer_io.115` (max_size / inline capacity dropped) | `small::max_size_vector` throws above its limit and Rust does not enforce it at the type; producers size to the limit (`webseed.002` asserts, `handshake.003` checks at push). Capacity is not observable. cache.001 remains a justified divergence from the Phase 3 handover. |

## 6. The three Phase 3 behaviour fixes

| Fix | Test | Result |
| --- | --- | --- |
| **tr_dht.020** (`dht.bootstrap` port parse, `std::istringstream >> uint16_t`) | `dht` mode: the real `tr_dht` of both builds against a mock libdht and 5 ms mock timers (the harness of upstream `dht-test.cc`), bootstrap files written to a temp dir, nodes pinged recorded in order. 82 files: ports 0, 80, 65535, 65536 and above, 4294967295/6, 20-digit numbers, `-1`, `-80`, `-65535`, `-65536`, `-0`, `+80`, `+`, `-`, `80abc`, `abc`, `0x50`, `080`, `8.5`, `1e3`, extra columns, tabs, CRLF, missing port, IPv6 and bracketed IPv6, `localhost`, blank and comment lines, random multi-line mixtures | 82 / 0 (including clamping to 65535 and negation modulo 65536) |
| **remote.361** (`CURLAUTH_ANY`) | (a) C value computed from the `curl.h` of both images with a compiled C program: `CURLAUTH_ANY=ffffffffffffffef` (`~CURLAUTH_DIGEST_IE`, `unsigned long` 64 bit) in the reference and the dev image; the Rust expression `!(1i64 << 4)` equals it. (b) Behaviour: `transmission-remote -n user:pass -l` against a stand-in that demands none, Basic, Digest, Basic or Digest, or NTLM only: the request sequences (method, path, `Authorization` scheme, session id) of the C++ and Rust clients are identical in all 5 modes | agree. Limit: the test is not shown to fail for the old `!0` value (not run) |
| **session.455** (`QueueInterval` 1 s, `SaveInterval` 360 s; the handover lists it among the fixes, DEV row withdrawn in favour of `pub const`) | `consts_session.cc` includes upstream `session.cc` and prints the compiled values; `difftest-lib consts` prints `session::QueueInterval/SaveInterval` | 1000 ms and 360000 ms on both sides |

Regression tests that stay in the tree (`tools/difftest/tests/lib_regress.rs`, run in the dev image with `cargo test -p difftest --test lib_regress`): `tr_dht_020_bootstrap_port_parse_matches_libstdcxx` (24 files with the C++ reference results as expected values; checks the first pings so resolver results appended by the daemon do not matter), `remote_361_curlopt_httpauth_equals_curlauth_any` (reads the expression from `remote.rs` and the macros from the image's `curl.h`), `session_455_intervals_equal_upstream` (compares with the constants parsed from `upstream/libtransmission/session.cc`). All three pass in the debug profile. Two more tests for A1 and A2 are `#[ignore]`d and fail until fixed (`cargo test -p difftest --test lib_regress -- --ignored`).

## Rust debug profile

The same cases ran against the Rust debug build (`debug_assertions`, overflow checks, `TR_ASSERT`): 0 records differ from the release build in every mode, no panic.

## Not covered, and limits

- `daemon.rs` (23), announcer/handshake/tr_udp/blocklist/net-adapters and similar fmt rows are log-message formatting inside the daemon; their text is not differential-tested here (U5 swarm exercises the code paths, not the text).
- `tr_strbuf.001`-`019` (`basic_memory_buffer` replaced by `Vec`) are covered indirectly by every path that builds a `tr_pathbuf`/`tr_strbuf`; there is no separate seam.
- Rapidjson rows are U1's.
- `transmission-remote` is tested against a canned server, not a live daemon; the `-a` add paths show request bodies only.
- Floating-point formatting is compared against one C++ standard library (libstdc++ on aarch64 glibc); musl or x86-64 may differ in the C++ itself.
- Whole-program runs set `TZ=UTC`; local-time formatting with other zones is not covered.
