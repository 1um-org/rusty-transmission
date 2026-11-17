# HK-12 tools coverage gap: area review

Scope: the 59 files in the task split T179-T192 (listed in `handover/coord-3.md`) (test, diff, soak and analysis tooling: Python, shell, C/C++ differential drivers). The haiku finding files are `docs/audit/files/<path>.md`; the 221 BUG? claims are in the finding files. `tools/rpcdiff/report.py` has no finding file, so I reviewed it directly.

A tool bug is CONFIRMED only if it can do one of these:
- make a gate pass wrongly;
- hide a divergence;
- crash or hang a run, or abort a whole report because of one anomaly in the daemon under test (DUT);
- corrupt or delete data;
- overflow memory;
- record wrong numbers as evidence.

These are REJECTED with a reason:
- a loud failure on harness-controlled input (usage errors, the tool's own corpus, operator-chosen torrents);
- latent paths that the current callers or the pinned upstream cannot reach;
- cosmetics. These move to Simplification.

Duplicates checked against `docs/audit/review/tools-sys-infra.md`:
- "Housekeeping and tooling" and the A15-B rows: A15-B23..B26 are the Rust-driver twins of HK12-B36..B40, and A15-B28 is the Rust twin of B41.
- `docs/audit/PLAN-units-bugs.md` BUG-53.

None of the rows below duplicates a planned row. The C++ driver rows are counterparts and should land together with BUG-53 so that the record streams stay identical.

## Summary

- **Claims judged:** 224, i.e. the 221 haiku claims plus 3 claims on `report.py` (the haiku hints at :95 and :236, plus one finding of my own at :61-64).
- **Confirmed:** 64 claims, folded into 41 rows (HK12-B1..B41).
  - 5 medium: B24, B26, B27, B29, B32.
  - 36 low.
  - No critical or high.
  - None is upstream-inherited.
- **Rejected:** 160 claims (159 haiku claims and the `report.py:95` hint).
- **Check:** 64 + 160 = 224.
- **Unsafe in the area:** 0 Rust `unsafe`. The area holds no Rust code: the Rust drivers are `tools/difftest/src/**` and belong to A15.
  - C/C++ memory hazards: 5 groups, all removable by local checks. See Unsafe removal.
- **Rewrite candidates:** 2 small DRY rewrites (one shared bencode helper; one merged difftest comparer). Both haiku "REWRITE: yes" items are rejected (overloads parser, peer session harness).

## Confirmed bugs

| id | sev | where | what | fix sketch | regression-test idea | up |
|---|---|---|---|---|---|---|
| HK12-B1 | low | `tools/swarm/dhtlab.py:126-127,147,163-167,184` | A KRPC query whose `a` is not a dict, or whose `port` is not an int in 0..65535, raises outside any `try`. `run()` (`:175-184`) has no guard, so the lab thread dies and every virtual DHT node goes silent for the rest of the run. That happens on DUT input, and the next DHT scenario then fails for an unrelated reason. | `if not isinstance(a, dict): count parse_error; return`. Accept the port only as an int in 1..65535. Wrap `handle()` in `try/except Exception` and count `handler_error`. | Send `d1:ad...` with `a` as a list, and an announce with `port=70000`; the lab then still answers a ping. |
| HK12-B2 | low | `tools/swarm/dhtlab.py:65-67` (loops `:54-63`) | A negative string length moves the cursor backwards. The datagram `l-3:e` makes `bdecode` return the same index forever: an infinite loop on the lab thread (a hang). | Reject `n < 0` and `j+1+n > len(b)` with `ValueError` (already caught as parse_error). Better: the shared decoder from Rewrite R1. | Feed `b"l-3:e"`: a parse_error within 1 s. |
| HK12-B3 | low | `tools/swarm/tracker.py:114-115` vs `:220-225` | `/admin/set?allow=` runs `ALLOW.clear()` and rebuilds it without `LOCK`, while `do_announce` reads `ALLOW` under `LOCK`. An announce that races the update gets either a `KeyError` (no reply) or an unfiltered peer list, which defeats the scenario's peer filtering. | Build the new dict locally and swap it under `LOCK`. | A thread that hammers announces while another toggles `allow`: never a KeyError, and never a peer outside the allow set. |
| HK12-B4 | low | `tools/swarm/ut_udp.py:64-65` | An unknown mode kind (typo, e.g. `slow-conect:5`) silently runs the `normal` path. The log and file name then claim a scenario that was not run. | Validate `kind` against the set of handled kinds; exit 2 otherwise. | `ut_udp.py --mode bogus` exits 2. |
| HK12-B5 | low | `tools/swarm/ut_udp.py:176` | The "dead tracker" socket is not referenced, so CPython closes it at once and 127.0.0.2:6969 is no longer held. The comment claims a bound, silent port. The scenario then depends on ICMP handling instead of a silent peer. | Keep the socket in a module variable for the life of the run. | Assert that `ss -lun` shows 127.0.0.2:6969 bound after start. |
| HK12-B6 | low | `tools/swarm/webseed.py:121-126` | If `f.read()` returns `b""` (file shrank after the size check at `:82`), `left` never decreases and the handler thread spins forever. | `if not chunk: break`. Log a short read. | Truncate the served file mid-response: the handler returns, and `sent < length` is logged. |
| HK12-B7 | low | `tools/soak/analyse.py:21-22,311-312` | `COUNTER_FOR` has no `VERIFY-FAILED` or `LIMITS-FAILED` keys (the driver emits them at `driver.py:477,722`). The reference column of the failure table prints `n/a` instead of the reference daemons' `verifies_failed` and `speed_failed` counts. | Add `"VERIFY-FAILED": "verifies_failed", "LIMITS-FAILED": "speed_failed"`, and derive event keys as `<ACTION>-FAILED`. | Fixture driver.log with one VERIFY-FAILED plus a counters.json: the row shows the reference count. |
| HK12-B8 | low | `tools/soak/analyse.py:50-54,361-363` | A missing daemon log is read as `""`. Section 7 then reports 0 lines and 0 panics, which reads as a clean daemon instead of missing evidence. | `read(path, required=True)` returns None. Print "MISSING" in the row. | Delete `rs1.log` from a fixture: the row says MISSING. |
| HK12-B9 | low | `tools/soak/analyse.py:363`; `tools/soak/driver.py:645` | The panic patterns `abort`/`backtrace` match ordinary words ("aborted announce"). LOG-PANIC events and the panic column are inflated, so the evidence carries wrong numbers. | Match `\bpanicked at\b`, `\babort(ed)? \(core dumped\)`, `SIGABRT`, `RefCell`, `stack backtrace:`; keep one shared regex. | Log fixture "announce aborted" counts 0, and "thread 'x' panicked at" counts 1. |
| HK12-B10 | low | `tools/soak/driver.py:200-203` | For `n` < 2, the slice `small[:n-2k]` goes negative: `n=1` returns 21 torrents and `n=0` returns 20. A shake-down run then uses another catalogue than it asked for. | `k = min(max(1, n // 5), n // 2)`; `small[:max(0, n - 2*k)]`. | `len(make_catalog(n)) == n` for n in 0..40. |
| HK12-B11 | low | `tools/soak/driver.py:424-427`, `:441-451` | A failed check after the remove (`raise` at `:425`) skips `HOLDS[tn].pop(dn)`. A failure after `d.remove(ih, False)` in `act_readd` leaves the copy marked complete. Later picks then act on torrents that the daemon no longer holds, and the cascade of ACTION-ERRORs is charged to other actions. | Update `HOLDS` in a `finally` that runs after any remove attempt, based on `d.get(ih)`. | Fake daemon whose `get` still lists the torrent: `HOLDS` no longer marks it complete. |
| HK12-B12 | low | `tools/soak/sampler.py:113-118` | The SAMPLE-NOW mtime is read after `sample(rpc)`. A trigger written during a sample is missed, and the shutdown sample (driver sleeps 8 s, `driver.py:761-762`) can come a period late, after the daemon has closed. | Take `seen` before `sample()`. | Write SAMPLE-NOW during a slow fake `sample`: an extra sample within 2 s. |
| HK12-B13 | low | `tools/rpcdiff/capture_remote.py:101-106,124` | If the daemon never answers, the probe loop falls through and every invocation fails. The script still overwrites the requests file with a near-empty capture (only settle/await ops) and exits 0. | After the loop, `sys.exit("daemon not ready")`. Also exit non-zero if any non-`--exit` command produced no request. | Run with no daemon binary: exit non-zero and OUT not written. |
| HK12-B14 | low | `tools/rpcdiff/rpcdiff.py:295-296,268` | An unknown `{{kind:name}}` token becomes the literal `@kind:name` and is sent to both daemons. A corpus typo then tests the wrong input with no error. | Raise on any kind not in the known set (in `sub_raw` and for unknown `@` prefixes in `sub`). | `sub_raw("{{bogus:x}}")` raises. |
| HK12-B15 | low | `tools/rpcdiff/rpcdiff.py:379-384` | In table format, `zip(keys, row)` drops trailing values of a row that is longer than the header. An extra column in the Rust table is not reported. | If `len(row) != len(keys)`, record an `array-length` diff for that row. | Ref `[["a"],[1]]` vs Rust `[["a"],[1,2]]`: one diff. |
| HK12-B16 | low | `tools/rpcdiff/rpcdiff.py:525-537` | `settle` gives up after ~20 s with torrents still checking or downloading and records nothing. The next request runs unsettled, and its timing-dependent diff is charged to the implementation. | Return a flag. Record `settle-timeout` in the step and the report. | Fake daemon stuck in status 2: the step carries `settle_timeout: true`. |
| HK12-B17 | low | `tools/rpcdiff/report.py:61-64` | A manifest group without a result file is skipped silently: it is missing from the per-group table and the totals. A harness failure, which `scripts/rpc-diff.sh:171` only echoes (A15-B6), then disappears from the report. | Print `!! group X: no result file` and count it. Exit 1 so that A15-B6's `report_rc` sees it. | Delete one `<group>.json` from a fixture: the report flags it and exits 1. |
| HK12-B18 | low | `tools/rpcdiff/report.py:236` | The condition is inverted: `rl[0] if rl is None else ...`. A resume file without `ratio-limit` raises TypeError and is printed as "resume unreadable (TypeError)" in the D-163(a) evidence. | `"absent" if rl is None else {...}`. | Resume fixture without `ratio-limit` prints `resume ratio-limit=absent`. |
| HK12-B19 | low | `tools/diskcompat/compare.py:297,380,315-316` | `cb.get(k) + 1` / `+ 2` / `>=` raise TypeError when a stats key is missing on one side. `.d["torrents"]` raises KeyError when one daemon's view lacks it. One DUT anomaly aborts the whole disk-compat report. | Missing key: record a FAIL row with `None`. Torrents: `.d.get(...)` and record `error`. | Views fixture without `session_count` in one side: the report is written with a FAIL row. |
| HK12-B20 | low | `tools/diskcompat/compare.py:404` (`diff_views :260-277`) | The cold2 strict session view claims "peer_port ignored", but nothing drops it. Every run reports a spurious `peer_port` difference between two random-port daemons. | Pass `extra_ignore={"peer_port"}` to `diff_views` for that view. | cold2 fixture with different ports: 0 diffs. |
| HK12-B21 | low | `tools/diskcompat/scenario.py:154-155,217-221` | `main` returns 0 even when populate calls failed. A failed `torrent_add` leaves `ids.get(k)` as None, and later `torrent_set` calls send `ids:[None]`. A populate that failed the same way on both sides passes as compatible. | Return 1 when `failed` is non-empty. Skip, and record, the sets for a missing id. | Fake RPC failing `torrent_add`: exit 1. |
| HK12-B22 | low | `tools/diskcompat/scenario.py:72,202,206-207` | `Rpc.__init__` builds a Daemon with `timeout=60`, but `rpc.dm = dm` swaps in the one from `:202` (default 20 s). A slow verify-heavy call can then mark the daemon dead. | Build one `Daemon(..., timeout=60)` and use it for `wait_ready` and `Rpc`. | `Rpc` object's `dm.timeout == 60` after `main` setup. |
| HK12-B23 | low | `tools/devcheck/devcheck.py:15-17,88-91,120` | `rd()` splits on `\n`, so a file ending in a newline counts one extra line, and a locator one line past EOF passes check 5. devcheck is a G0 gate (HK-04). | `len(f.read().splitlines())`. | Fixture DEV row pointing at `file:N+1` is flagged. |
| HK12-B24 | medium | `tools/depgraph/depgraph.py:683-699` | `graph` rewrites `LEDGER.csv` from scratch with every progress and evidence column set to `no` (229 rows currently `yes`). A re-run silently erases the project ledger. The file is git-tracked, so it can be recovered. | Merge: read the existing rows, keep the progress columns and notes, update only the derived columns. Or refuse when the file exists, unless `--force`. | Run `graph` on a fixture ledger with `translated=yes`: the value is kept. |
| HK12-B25 | low | `tools/depgraph/depgraph.py:482-484` | Test-module waves are overwritten in place in name order. A test that depends on another test module reads that module's old or new wave depending on sort order. | Two passes: compute into a new dict in topological order of test deps. | Fixture with tests `a -> b` in both name orders gives the same waves. |
| HK12-B26 | medium | `tools/pass-compare/pass_compare.py:95-96` | When no `tests::<stem>` module matches, `pool` falls back to the whole log. A same-named test from another module or binary counts as this file's pass, so the parity gate can pass wrongly. | No fallback. Report the file as "module not found" and count all its cases missing. | Log without the module but with a same-named fn elsewhere: the cases count as missing, exit 1. |
| HK12-B27 | medium | `tools/pass-compare/pass_compare.py:83,107` | `"ok" in st and "FAILED" not in st` counts a status list of `ok` plus `ignored` as passed, which contradicts the docstring (`:14`, "ignored counts as failed"). | `all(x == "ok" for x in st)`. | Status `[ok, ignored]` counts as failed. |
| HK12-B28 | low | `tools/u10c/measure.py:67-71` | When the timed window ends with the workload still running, the shell subprocess is neither waited for nor killed. It keeps loading the daemons during the next measurement window. | `proc.terminate(); proc.wait(10)`, then `kill`. Record "workload cut". | `--cmd 'sleep 30'` with SECS=1: no orphan `sleep` after exit. |
| HK12-B29 | medium | `tools/u11/stall.py:96-111` | `maxgap` is updated only on a progress change, so the last no-progress gap, which ends with completion at `:102-103`, is never counted. RUN-OK `maxgap` under-reports, and summarize's "gaps ≥ 25 s" column is the BUG-09 gate ("0 runs with a ≥ 25 s gap"). | Before `break`, `maxgap = max(maxgap, time.monotonic() - last_change)`. | Fake daemon: 30 s without progress, then completion: maxgap ≥ 30. |
| HK12-B30 | low | `tools/u11/stall.py:247-249,273-279,292-299` | Chaos ops have no `try/finally`. A failure after `torrent_stop` leaves the seeder's copy stopped. A failure after `remove` leaves it removed (the re-added ih is also discarded). A failure after the noise `add` leaves the side torrent on the leecher. Later stalls are then charged to the leecher implementation. | Do the undo step in a `finally` (start, re-add, or remove), and log a failed undo as CHAOS-RESIDUE. | Fake `torrent_start` raising once: the next op sees the seeder started. |
| HK12-B31 | low | `tools/difftest/compare.py:62-65` | When only ERRMSG differs and one side has no ERRMSG (or both are ERR and one has no ERRCODE), `ra[...]` / `rb[...]` raise KeyError and the whole parser comparison aborts. | `.get(k, ['<absent>'])[0]`. | Records `{STATUS:[ERR],ERRMSG:[x]}` vs `{STATUS:[ERR]}`: one class, no crash. |
| HK12-B32 | medium | `tools/difftest/compare_lib.py:35-42` | `classify` files any pct/values pair that has `nan` and `NaN` anywhere as the explained `fmt-nan`. It files every clients case with an `-WT`/`M`/`Q` prefix as the explained `clients-equal_range`, looking only at the input. Any other difference in those records is excluded from UNCLASSIFIED, the GL gate counter. | fmt-nan: compare after normalising only the nan token (`re.sub(r"-?nan", "NaN", c) == r`). clients: also require that the outputs differ only in the client name chosen by the equal_range rule. Otherwise UNCLASSIFIED. | pct record with nan plus another digit differing is UNCLASSIFIED. |
| HK12-B33 | low | `tools/difftest/compare_lib.py:58-60,86-108` | A missing `cases/<mode>.cases` reads as 0 cases. The mode prints `0 0 0 0` and adds nothing to UNCLASSIFIED, so a lost corpus passes. | Missing or empty cases file: an error row and a non-zero exit. | Remove `pct.cases`: the report flags it and exits 1. |
| HK12-B34 | low | `tools/difftest/compare_peer.py:84` (also `compare.py:48`) | The loop iterates only the C++ records. An input whose C++ record is missing (C++ driver crashed or skipped it) is not counted or compared, and `inputs=` shrinks silently. | Iterate `sorted(set(a) \| set(b) \| set(os.listdir(cdir/mode)))`; a missing side is `MISSING`. | Drop one record from the cpp fixture: one MISSING-cpp class. |
| HK12-B35 | low | `tools/difftest/cpp/build.sh:21` | `driver.cc` is built without `-DNDEBUG`, unlike `build_lib.sh:12`, `build_peer.sh:11` and the NOFMA object `:17`, and unlike the release reference. Header-inlined asserts in the driver's TU can abort where the shipped reference does not, so the GP baseline is not the stock build the report title claims. | Add `-DNDEBUG` (one shared flags file for the three scripts, see Simplification). | GP record stream unchanged after the flag; a malformed input that hits a header assert gives the same record as the reference daemon. |
| HK12-B36 | low | `driver.cc:269-270`, `driver_lib.cc:99-102,614-616`, `driver_peer.cc:538-539` | A missing or unreadable input or case file becomes empty data with exit 0. `unhex` accepts non-hex characters and odd lengths. Both mirror the Rust side (A15-B25), so the two sides agree on garbage and a harness error is invisible. | `is_open()` check; exit 2 with the path. Validate hex and exit 2. Same exit codes as A15-B25. | A nonexistent path and a `zz` hex field both give exit 2. |
| HK12-B37 | low | `driver.cc:261-262`, `driver_lib.cc:608-609`, `driver_peer.cc:525-526` | `fdopen(dup(1))` and `dup2` are unchecked. With fd 1 closed or the fd table full, `rec_out` is NULL and every `fprintf(rec_out, ...)` is UB (crash). C++ twin of A15-B24. | Check each call; `perror` and exit 2. | Run with `>&-`: exit 2 and a message. |
| HK12-B38 | low | `driver_lib.cc:154-158,198-201` | `buflen` from the case file is passed with a fixed `std::array<char,128>` to `to_string(buf, buflen)` and `tr_clientForId(buf, buflen, id)`. Any `buflen` > 128 writes past the stack array. `esc(std::data(buf))` reads past it if all 128 bytes are filled without a NUL. Latent: the corpus uses ≤ 80. C++ twin of A15-B23. | `buflen = std::min(buflen, buf.size() - 1)`; keep a terminator. | Case `<id> 1000` under ASan: one record, clean. |
| HK12-B39 | low | `driver_peer_session.inc:14-31,100,196-210,454-471,463-466,528-537` | Every wait ignores its timeout. After `on_session` gives up, its `[&]` closure can still run on the session thread and write to dead stack frames (`remove_torrent :108-113`, the handshake `&result :463-466`): a use-after-return. Verify (`:100`) and `settle` (`:196-210`) give up silently, so partial OUT is emitted as complete, and `io` may be null at `:528-537`. C++ twin of A15-B26. | On any timeout, print `STATUS HARNESS <what>` and `std::abort()`. Never continue. | Env hook that delays one session closure past MaxWaitSecs: the driver aborts with the HARNESS record (same as A15-B26). |
| HK12-B40 | low | `driver_peer_session.inc:36-37,134-136,444-448,482-483` | `mkdtemp` can return NULL, and `std::string` built from NULL is UB. `evutil_socketpair`, `make_socket_nonblocking`, `bind`, `listen` and `accept` are unchecked, so fd −1 flows into `send_all`/`recv`/close and later records describe a broken setup. | Check each call; `STATUS HARNESS` and abort, as in B39. | `ulimit -n 8`: the driver aborts with a HARNESS record instead of emitting OUT records. |
| HK12-B41 | low | `tools/u10d/check.py:5-14` | Empty stdin prints `checked 0 cases, 0 mismatches` and exits 0. A failed `u10d-wide emit` (A15-B28: it exits 0 on bad usage) piped without `pipefail` passes the check. | Exit 1 when `n == 0`. Optional `--expect N`. | `printf '' \| check.py` exits 1. |

## Unsafe removal

The area has no Rust `unsafe`: 0 now, so 0 removable. The Rust drivers' `unsafe` belongs to A15 (`tools/difftest/src/**`). The C/C++ memory hazards below are fixed with local checks. They must stay C++, because they are the reference side and link upstream `libtransmission.a`, so no crate or std replacement applies.

| hazard | where | fix | depends |
|---|---|---|---|
| stack buffer overflow (`buflen` > 128) and over-read (no NUL) | `driver_lib.cc:154-158,198-201` (B38) | clamp to `size-1` | land with A15-B23 (same corpus, same records) |
| NULL `FILE*` use after unchecked `fdopen(dup(1))` | 3 drivers (B37) | check, exit 2 | with A15-B24 |
| use-after-return through `[&]` closures that outlive a timed-out wait | `driver_peer_session.inc` (B39) | abort on timeout | with A15-B26 (identical HARNESS record) |
| `std::string` from a NULL `mkdtemp`; fd −1 into syscalls | `driver_peer_session.inc` (B40) | check, abort | B39 |
| call through a NULL `dlsym` result | `timeshim.c:35-37` | hardening only: `if (!real) abort();` plus constructor init (claim rejected as unreachable on glibc) | none |

Preference rule (std, then an established crate, then a port): not applicable. Nothing here is a Rust `unsafe` or an FFI dependency that can be replaced; the C++ drivers exist to run the reference.

## Rewrite candidates

- **R1. One bencode helper for the Python tools.**
  - Why rewriting beats patching: five copies of a hand-written decoder exist, at `swarm/dhtlab.py:46-67`, `swarm/scen_u7.py` (via its import), `realtorrent/rt_driver.py:38-63`, `rpcdiff/rpcdiff.py:218-243` and `swarm/swarm.py`. Each lacks length and depth checks, and B2 exists in one of them. Patching five copies repeats the same fix.
  - Target design: `tools/common/bencode.py` with stdlib only, `decode(b, spans=False)` and `encode(v)`. It is strict: non-negative lengths in bounds, integer syntax, max depth 64, and raises `ValueError`. With `spans`, it returns `(value, start, end)` for dict values, as `_bdec` does now. The callers import it through `sys.path` as `report.py` does.
  - Risk: low.
  - Behaviour kept by: GRPC, GS (u7/u8), and the realtorrent smoke (`scripts/docker-smoke.sh`) unchanged; unit tests on the five current call shapes.
- **R2. Merge `difftest/compare.py` and `difftest/compare_peer.py` into one comparer.**
  - Why: the two compare loops, class keys, example printing and `--examples` parsing are near-identical (`compare.py:40-87` vs `compare_peer.py:75-117`). B31 and B34 need the same fix in both.
  - Target design: `compare_records(cdir, odir, a_ext, b_ext, modes, mask=None, extra_key=None)` iterates the union of input names and is used by both entry points (thin `main`s that keep today's output format).
  - Risk: low.
  - Behaviour kept by: GP and GPe report files byte-identical on the current outputs (diff before and after).

Haiku REWRITE items judged and rejected:
- `overloads.py`: a libclang or tree-sitter parser would be over-engineering for a frozen Phase-1 generator whose output is committed.
- `driver_peer_session.inc`: the hazard is the ignored timeouts. Abort-on-timeout (B39/B40) removes it without restructuring, which keeps the harness in step with A15-B26.

## Rustification

None recommended. The Python tools are stdlib-only scripts that run inside the reference and dev images (the reference image has no Rust toolchain). The C++ drivers are the reference side by definition. The Rust drivers already exist (A15). Moving the comparers or harnesses to Rust adds a build step to images that do not need one (YAGNI).

## Simplification (DRY/YAGNI/KISS, complexity)

- Shebangs `#!/usr/bin/env python3 -I` (`overloads.py:1`, `pass_compare.py:1`) do not work when run directly. Use `#!/usr/bin/env -S python3 -I`, or drop `-I` from the shebang.
- Dead or no-op code:
  - `scen_u7.py:233` (identical ternary arms) and `:883` (overwritten `ctx.t0`);
  - `rpcdiff/gen_corpus.py:315,707` (`[:0]` expressions; write the literal intent);
  - `difftest/gen_lib_cases.py:139,161` (`[:max(n, len)]` no-op; drop it or honour `--count`);
  - `rpcdiff.py:59,70` (an entry added and popped);
  - `report.py:95` (identical arms), `report.py:182-183` (`elif not stopped: pass`) and `report.py:197` (local import);
  - `u11/summarize.py:4-5,6/41,28` (double import, double `root`, dead `setdefault` loop).
- Fix the stale comment at `scen_u8.py:1031` (step E removes the peer, it does not add it).
- Fix the cell count at `soak/analyse.py:193` (12 vs 11).
- `soak/driver.py:475`: add parentheses.
- `soak/driver.py:556-557`: use `traceback.format_exception(e)` (the current call returns `NoneType: None`).
- Resource hygiene (`with` blocks): `swarm.py:287`, `capture_remote.py:75-79` (close the HTTPConnection), `compare_peer.py:107` / `compare.py:74` (sort by `os.path.getsize`, not by re-reading every file).
- One shared `FLAGS`/`INC`/`LIBS` file for `difftest/cpp/build*.sh` (three copies of a 1 kB include line; this also prevents B35-style drift). Add `#include <chrono>` in `consts_session.cc`.
- `timeshim.c`: resolve `real` in a `__attribute__((constructor))`; this removes the lazy-init race.
- One `usage()` helper per CLI script for the usage-error claims rejected below (argv count, `--examples` without a value, SECS=0 without `--cmd`). This is optional and has no correctness impact.
- R1 and R2 above (DRY).

## TEST-ONLY candidates

None. Every file in the area is an entry point: a CLI script, a shell harness, or a driver binary invoked by `scripts/*.sh`. None is a library function reachable only from tests.

## Rejected haiku claims

Format: `finding-file:LINE — reason`. Finding files are relative to `docs/audit/files/`.

- tools/swarm/addroute.py.md:28-31 — EEXIST means a default route already exists, which is all the script needs (connect() learns a source address). Only the message wording is off.
- tools/swarm/addroute.py.md:27 — the kernel's NLMSG_ERROR ack is always ≥ 36 bytes; a short read would crash with a non-zero exit (loud).
- tools/swarm/addroute.py.md:17 — an unresolvable host exits non-zero with a traceback; loud.
- tools/swarm/scen_u7.py.md:89-92 — metainfo comes from transmission-create (`swarm.py:278`), which writes canonical sorted bencode, so the re-encoding equals the original info bytes.
- tools/swarm/scen_u7.py.md:233 — both arms give the correct count; style (Simplification).
- tools/swarm/scen_u7.py.md:254 — `p.top` is a fixed payload or file name; an empty name would already fail transmission-create.
- tools/swarm/scen_u7.py.md:380-381 — every scenario starts with `Swarm.baseline` (`swarm.py:346-356`), which disables the up limit and verifies by read-back.
- tools/swarm/scen_u7.py.md:883 — dead assignment (`xfer` sets t0 at the same instant); Simplification.
- tools/swarm/scen_u7.py.md:903-904 — the next scenario's `baseline()` sets `dht_enabled` False and verifies it.
- tools/swarm/scen_u7.py.md:940-943 — `pre` runs synchronously in the same iteration; correct, as the claim says.
- tools/swarm/scen_u7.py.md:953-954 — the run still fails loudly; only which exception is reported differs.
- tools/swarm/scen_u8.py.md:956 — runs in a Docker container, where `/etc/hosts` maps the hostname to the container's network address.
- tools/swarm/scen_u8.py.md:1031-1035 — the drop while connected is observed in phase C (`C.peers_connected_after_enable`); the step-E comment is stale (Simplification).
- tools/swarm/scenarios.py.md:42 — no caller passes an empty list.
- tools/swarm/swarm.py.md:499-500 — no caller passes `keep=True` (only the default at `:387`); the next baseline resets the limit.
- tools/swarm/swarm.py.md:477 — `main` calls `sw.wait_ready()` (`:573`), which resolves every daemon's IP before any scenario.
- tools/swarm/swarm.py.md:459-463 — the TypeError is caught at `:491` and recorded as a failed "round completed" check.
- tools/swarm/swarm.py.md:287 — CPython closes the file by refcount; style (Simplification).
- tools/swarm/tracker.py.md:215-217 — admin values come from the harness's own calls; a bad one fails loudly at the caller.
- tools/swarm/tracker.py.md:248-252 — needs a DUT announcing an invalid port; the request then fails visibly (no reply), so no check can pass because of it.
- tools/swarm/tracker.py.md:168-169 — intentional: the fixture tracker serves IPv4 compact peers only (comment), and the swarm is IPv4.
- tools/swarm/tracker.py.md:318-322 — no client sends a zero-hash UDP scrape; the tracker is a fixture, not the unit under test.
- tools/swarm/ut_udp.py.md:192-197 — the next call fails with a traceback, and `ut_udp.sh` prints rc; loud.
- tools/swarm/ut_udp.py.md:200-202 — traceback and non-zero rc; loud.
- tools/swarm/webseed.py.md:118 — needs concurrent deletion of payload files; the client then sees a closed connection, a correct failure signal.
- tools/swarm/webseed.py.md:63-64 — admin values come from the harness; loud on error.
- tools/soak/analyse.py.md:225 — `since` is positive for any daemon with ≥ 2 one-minute samples, and such a daemon has non-zero CPU (also `:232`).
- tools/soak/analyse.py.md:193 — markdown cell count; cosmetic (Simplification).
- tools/soak/driver.py.md:475 — evaluates as intended, `A or B or (C and D)`; readability only (Simplification).
- tools/soak/driver.py.md:556-557 — only the traceback text is lost; the event and counter are still emitted (Simplification).
- tools/soak/driver.py.md:633-634 — daemon logs are opened with `>>` (`docker/soak/daemon-entry.sh:16`) and never truncated during a run.
- tools/soak/sampler.py.md:81-83 — `flock` on a local or bind-mounted file does not fail in practice; the duplicate needs that failure plus a race on an empty file.
- tools/rpcdiff/capture_remote.py.md:111 — TimeoutExpired aborts before OUT is written; the old corpus stays intact (loud).
- tools/rpcdiff/capture_remote.py.md:97 — each run is a fresh `--rm` container.
- tools/rpcdiff/capture_remote.py.md:19 — usage error; loud.
- tools/rpcdiff/capture_remote.py.md:75-79 — about 150 requests per run; harmless (Simplification).
- tools/rpcdiff/capture_remote.py.md:81 — transmission-remote sends only UTF-8 JSON.
- tools/rpcdiff/capture_remote.py.md:90 — transmission-remote never GETs the RPC path; latent.
- tools/rpcdiff/gen_corpus.py.md:161 — checked: 31766 chars follow `session_accessors()`, and all 56 `try_emplace` keys fall inside the window.
- tools/rpcdiff/gen_corpus.py.md:35 — checked: both tables end at their own `} };` in the pinned `api-compat.cc`.
- tools/rpcdiff/gen_corpus.py.md:59 — a generator over the pinned upstream that prints a warning; not a gate.
- tools/rpcdiff/gen_corpus.py.md:315 — deliberate duplicate-magnet case; the `[:0]` text is dead (Simplification).
- tools/rpcdiff/gen_corpus.py.md:707 — the id is "batch-empty-again", so a second empty batch is the intent (Simplification).
- tools/rpcdiff/gen_fixtures.py.md:15 — called only by scripts with the documented token; latent.
- tools/rpcdiff/gen_fixtures.py.md:14 — usage error; loud.
- tools/rpcdiff/gen_fixtures.py.md:59 — `-t ""` is transmission-create's tier separator; deliberate.
- tools/rpcdiff/rpcdiff.py.md:59 — a dead table entry with no behaviour (Simplification).
- tools/rpcdiff/rpcdiff.py.md:112 — the reference never emits duplicate keys, and a Rust-only duplicate makes `keys()` differ, which is reported as key-order (`:400-401`).
- tools/rpcdiff/rpcdiff.py.md:264 — this is the daemon-side path: both daemons mount the fixtures at `/data` (same as `capture_remote.py:20`), while `--data` is the harness-side path.
- tools/rpcdiff/rpcdiff.py.md:277-279 — corpus tokens are generated and closed, and the only repeats are `x`/`m` (no `{{` in the output); an unclosed token fails loudly.
- tools/rpcdiff/rpcdiff.py.md:375-376 — rendering only: the diff is still recorded with its kind.
- tools/rpcdiff/rpcdiff.py.md:422-424 — `tracker_stats` always sits inside `torrents[...]`, so the path always has `[`.
- tools/rpcdiff/rpcdiff.py.md:484-491 — responses are shallow (the daemons return errors for deep requests); a RecursionError would be loud.
- tools/rpcdiff/rpcdiff.py.md:541 — `manifest.json` sits in the same `requests/` dir (`scripts/rpc-diff.sh:73`), so both load the same file.
- tools/realtorrent/rt_driver.py.md:327 — the only caller with `--download-dir ""` also passes `--check-dir` (`scripts/docker-smoke.sh:338`).
- tools/realtorrent/rt_driver.py.md:74 — operator-chosen legal torrents, read-only hashing; a traversal path would mismatch libtransmission's sanitised layout and fail.
- tools/realtorrent/rt_driver.py.md:433-436 — the check's intent is "no .part leftovers"; other extras are informational (naming).
- tools/realtorrent/rt_driver.py.md:227-231 — the exception exits non-zero with a traceback; loud.
- tools/realtorrent/rt_driver.py.md:215-216 — loud TypeError and non-zero exit.
- tools/realtorrent/rt_driver.py.md:197 — every invocation uses `python3 -I`, never `-O`.
- tools/realtorrent/rt_driver.py.md:469-474 — callers pass exactly two results; latent.
- tools/realtorrent/rt_driver.py.md:38-60 — operator-chosen torrents; a RecursionError is loud.
- tools/realtorrent/smoke_http.py.md:23-26 — an uncaught exception exits 1 and callers check rc; loud.
- tools/realtorrent/smoke_http.py.md:70-77 — loud (exit 1).
- tools/realtorrent/smoke_http.py.md:80-85 — loud (exit 1).
- tools/devcheck/devcheck.py.md:23 — StopIteration exits non-zero in CI; loud.
- tools/depgraph/depgraph.py.md:554-555 — the pinned upstream has the big SCC; loud otherwise.
- tools/depgraph/depgraph.py.md:521-531 — the plan assigns waves 1..5 only; latent.
- tools/depgraph/depgraph.py.md:705-707 — a missing git binary is loud; a non-git upstream prints a mismatch and refuses (correct).
- tools/overloads/overloads.py.md:1 — not executable and documented as `python3 -I ...` (Simplification).
- tools/overloads/overloads.py.md:47-49 — grep finds no `#if` with `?:`, `<<` or `>>` in the scanned upstream dirs; the output is frozen.
- tools/overloads/overloads.py.md:452 — every LEDGER module file exists in the pinned tree.
- tools/overloads/overloads.py.md:446-448 — checked: no two LEDGER header/source modules share a stem.
- tools/overloads/overloads.py.md:182-183 — a latent heuristic; `OVERLOADS.tsv` is a frozen Phase-1 artifact, not a gate.
- tools/overloads/overloads.py.md:72-74 — upstream digit separators group 3 digits, which the single-character literal regex cannot match.
- tools/pass-compare/pass_compare.py.md:1 — same as `overloads.py:1` (Simplification).
- tools/pass-compare/pass_compare.py.md:174 — run with `python3 -I`, never `-O`.
- tools/u10c/flat.py.md:17 — c++filt maps line for line; if it is missing, `dm[f]` raises (loud).
- tools/u10c/flat.py.md:26 — an empty profile shows as "samples 0", visibly empty; no wrong number.
- tools/u10c/measure.py.md:19-22 — loud ValueError.
- tools/u10c/measure.py.md:58-64 — usage error (SECS 0 without `--cmd`); Simplification.
- tools/u10c/measure.py.md:84 — the table is already printed and the error is loud; `scripts/u10c.sh` runs it from the repo root.
- tools/u10c/u10c.py.md:151-152 — usage error; loud.
- tools/u11/stall.py.md:164-166 — `t` is None only when the torrent has already vanished, so there is nothing left to remove.
- tools/u11/stall.py.md:186 — per-run seeding is intentional variety; not a correctness issue.
- tools/u11/summarize.py.md:15-16 — the try only skips projects without logs (expected); the regex parse cannot raise.
- tools/u11/summarize.py.md:35 — loud FileNotFoundError.
- tools/u11/trace_gaps.py.md:15-17 — the block number `b` is never printed or used in the per-second counts.
- tools/u11/trace_gaps.py.md:5 — only `t - t0` offsets are used; a DST change inside one trace is latent (UTC logs and containers).
- tools/difftest/compare.py.md:91 — usage error; loud.
- tools/difftest/compare_lib.py.md:297-299 — `lib-curlauth.sh:14` creates `.out` by redirection in the same iteration that creates `.log`.
- tools/difftest/compare_peer.py.md:121-122 — usage error; loud.
- tools/difftest/compare_peer.py.md:107 — inputs are the corpus the drivers ran on; performance only (Simplification).
- tools/difftest/cpp/build.sh.md:21 — (unquoted vars) fixed container paths without spaces.
- tools/difftest/cpp/build_lib.sh.md:18 — `consts_session` prints internal-linkage constants of its own TU; the linker's choice among external duplicates cannot change them.
- tools/difftest/cpp/build_peer.sh.md:12 — no value contains whitespace; latent.
- tools/difftest/cpp/build_peer.sh.md:12-14 — `set -e` stops on the link error; diagnostics only.
- tools/difftest/cpp/consts_session.cc.md:4 — QueueInterval and SaveInterval are anonymous-namespace constants of this TU, so the values printed are the compiled ones.
- tools/difftest/cpp/consts_session.cc.md:12-13 — it compiles; include hygiene (Simplification).
- tools/difftest/cpp/driver.cc.md:119-121 — `tr_variant` has exactly 9 alternatives (0..7 handled, default = Map); exhaustive.
- tools/difftest/cpp/driver.cc.md:80 — same: the switch is over the exact index.
- tools/difftest/cpp/driver.cc.md:112 — the parsers bound nesting (`variant-json.cc:202` MaxDepth 64; `benc.h:79` MaxDepth), so `dump` depth is bounded.
- tools/difftest/cpp/driver.cc.md:296-298 — mirrors the Rust driver's PANIC record; the lost detail is cosmetic.
- tools/difftest/cpp/driver_lib.cc.md:147-148 — the generated corpus has no negative values; if it did, the Rust parser rejects them and the record differs (visible).
- tools/difftest/cpp/driver_lib.cc.md:348 — every generated mime token has a colon; otherwise the records differ (visible).
- tools/difftest/cpp/driver_lib.cc.md:379 — generated piece sizes are ≤ 64·P; a truncation would differ visibly.
- tools/difftest/cpp/driver_lib.cc.md:384-385 — generated sizes are small; an overflow would differ visibly.
- tools/difftest/cpp/driver_lib.cc.md:391 — `init_sizes` handles 0 (`block-info.cc:14`), and the corpus never uses 0.
- tools/difftest/cpp/driver_lib.cc.md:171 — the unit enums are `enum class : uint8_t` (`values.h:19`), and the corpus units are 0..4.
- tools/difftest/cpp/driver_lib.cc.md:567-568 — a throwaway container with one process; the path includes the pid.
- tools/difftest/cpp/driver_lib.cc.md:570-571 — container `/tmp`; a failure would show as a differing `n=` record against the Rust side.
- tools/difftest/cpp/driver_lib.cc.md:573-574 — `event_base_new` fails only on OOM.
- tools/difftest/cpp/driver_lib.cc.md:578-589 — the exception becomes a PANIC record; one leaked base per failing case in a short-lived process.
- tools/difftest/cpp/driver_peer.cc.md:439 — the zero-padded 136-byte header is the deliberate corpus format, mirrored by the Rust driver.
- tools/difftest/cpp/driver_peer.cc.md:248 — the same deliberate design, mirrored on the Rust side.
- tools/difftest/cpp/driver_peer_session.inc.md:83 — diagnostics only; `tor == nullptr` is still reported.
- tools/difftest/cpp/driver_peer_session.inc.md:147-148 — session init ignores SIGPIPE (`session.cc:766`, `session-thread.cc:234`).
- tools/difftest/cpp/driver_peer_session.inc.md:190 — FIONREAD on a valid socketpair end does not fail.
- tools/difftest/cpp/driver_peer_session.inc.md:306 — the read runs inside `on_session`, on the session thread, where `peer_callback` also runs.
- tools/difftest/cpp/driver_peer_session.inc.md:312-320 — `tr_peerMsgs::create` returns a new object, never null.
- tools/difftest/cpp/driver_peer_session.inc.md:383-387 — PadMax instantiations are 512 (MSE pad max), always ≥ 10.
- tools/difftest/cpp/driver_peer_session.inc.md:431 — the constant 28-char base64 key decodes to exactly 20 bytes.
- tools/difftest/curlauth_server.py.md:24 — transmission-remote never sends a whitespace-only Authorization header.
- tools/difftest/curlauth_server.py.md:9-10 — the modes are the fixed list in `lib-curlauth.sh:10`.
- tools/difftest/curlauth_server.py.md:28 — deliberate: the test covers scheme selection (CURLAUTH_ANY), not credentials.
- tools/difftest/gen_corpus.py.md:123 — mangled seed literals are still valid fuzz inputs fed to both drivers; nothing is hidden.
- tools/difftest/gen_corpus.py.md:636-638 — stale inputs are run by both drivers; no divergence is hidden.
- tools/difftest/gen_corpus.py.md:672 — the scripts pass `--out`; usage.
- tools/difftest/gen_corpus_peer.py.md:281 — BEP 10: messages to the client use the client's own ids (libtransmission ut_metadata = 3), so 3 is correct.
- tools/difftest/gen_corpus_peer.py.md:343-362 — the same: `ltep(3, ...)` targets the client's advertised ut_metadata id.
- tools/difftest/gen_corpus_peer.py.md:459-461 — the pinned upstream test contains the chunks; latent.
- tools/difftest/gen_corpus_peer.py.md:520 — the scripts pass `--out`; usage.
- tools/difftest/gen_lib_cases.py.md:139 — a no-op slice that keeps all cases (Simplification).
- tools/difftest/gen_lib_cases.py.md:161 — the same (Simplification).
- tools/difftest/gen_lib_cases.py.md:98 — a pinned in-repo path; latent.
- tools/difftest/gen_lib_payload.py.md:7 — usage error; loud.
- tools/difftest/lib-curlauth.sh.md:13 — a fresh container per flavour, and the fixed loopback port is free.
- tools/difftest/lib-curlauth.sh.md:21-26 — each run is its own container.
- tools/difftest/lib-curlauth.sh.md:26-27 — a missing `c-value.txt` shows "<missing>" and `compare_lib` prints DIFFER (`compare_lib.py:304-309`).
- tools/difftest/lib-programs.sh.md:17 — fixed `/w` paths without spaces.
- tools/difftest/lib-programs.sh.md:18 — both asset dirs hold .torrent files, and both flavours would get the identical literal anyway.
- tools/difftest/lib-programs.sh.md:59 — `compare_lib.py:193-196` drops "creation date" for with-date and short-x.
- tools/difftest/lib-remote.sh.md:4-5 — usage; driven by `scripts/difftest-lib.sh`.
- tools/difftest/lib-remote.sh.md:14-16 — a fresh container, and the fixed port is free.
- tools/difftest/lib-remote.sh.md:142-143 — the same.
- tools/difftest/remote_stub.py.md:199-202 — request bodies are logged verbatim and compared between flavours, so malformed JSON shows as a log diff.
- tools/difftest/remote_stub.py.md:232-233 — the stub answers both flavours identically, and the request bodies are compared.
- tools/difftest/remote_stub.py.md:215 — the canned semantics are the same for both flavours.
- tools/difftest/repro/lib-remote-list-tie-order.sh.md:5 — a manual repro helper, run from the repo root.
- tools/difftest/repro/lib-remote-list-tie-order.sh.md:9 — a manual helper; harmless.
- tools/difftest/repro/lib-remote-zero-length-file.sh.md:5 — a manual repro helper, run from the repo root.
- tools/difftest/run_driver.py.md:60-67 — records carry their own names (`== name`) and are compared by name; the position only sets where a batch restarts.
- tools/difftest/run_driver.py.md:25 — usage error; loud.
- tools/difftest/timeshim.c.md:35-37 — glibc always resolves `clock_gettime` via RTLD_NEXT (hardening noted under Unsafe).
- tools/difftest/timeshim.c.md:38 — both binaries read wall time via `time`/`gettimeofday`/`clock_gettime(CLOCK_REALTIME)`; a missed path would show as a diff, not hide one.
- tools/difftest/timeshim.c.md:37-41 — `CLOCK_REALTIME` with a valid pointer does not fail.
- tools/difftest/timeshim.c.md:32-36 — benign: both threads store the same pointer (Simplification: constructor init).
- tools/u10d/check.py.md:6 — a malformed line fails loudly (non-zero exit).
- tools/u10d/check.py.md:8 — the emitter never produces mod 0, and it would fail loudly.
- tools/rpcdiff/report.py:95 (no finding file) — identical ternary arms; cosmetic (Simplification).

Confirmed haiku claims are grouped into these rows, by claim index (the n-th BUG? line across the finding files, in the scope order listed in `handover/coord-3.md`, which also gives the command that regenerates the list). Every index not listed here is in the rejected list above.

| row | haiku claims (claim index) |
|---|---|
| B1 | 4, 5 |
| B2 | 6 |
| B3 | 22 |
| B4 | 27 |
| B5 | 28 |
| B6 | 31 |
| B7 | 34 |
| B8 | 37 |
| B9 | 38, 43 |
| B10 | 39 |
| B11 | 41 |
| B12 | 45 |
| B13 | 49 |
| B14 | 66 |
| B15 | 68 |
| B16 | 71 |
| B17 | own finding (report.py:61-64) |
| B18 | report.py:236 hint |
| B19 | 73, 75 |
| B20 | 74 |
| B21 | 76, 77 |
| B22 | 78 |
| B23 | 91 |
| B24 | 94 |
| B25 | 93 |
| B26 | 104 |
| B27 | 105, 106 |
| B28 | 112 |
| B29 | 115 |
| B30 | 118, 119, 120, 121 |
| B31 | 126, 127 |
| B32 | 129, 130 |
| B33 | 131 |
| B34 | 133 |
| B35 | 136 |
| B36 | 143, 151, 163, 164 |
| B37 | 144, 162, 165 |
| B38 | 149, 150 |
| B39 | 168, 171, 175, 182, 183 |
| B40 | 169, 172, 180, 181 |
| B41 | 220 |

Totals: 62 haiku claims are confirmed and 159 rejected (221). Of the 3 `report.py` claims, 2 are confirmed and 1 rejected. That gives 64 confirmed and 160 rejected, 224 judged.

## Coverage

- **Read:** the finding files (all 221 BUG? claims of the 58 existing finding files), and every cited source range plus its surroundings in all 58 files.
- **Sampled sections:** I read `docs/audit/files/tools/u11/summarize.py.md` in full. Across all 58 finding files I extracted the `## UNSAFE` and `## REWRITE?` sections: the two "yes" rewrites are judged above, and no UNSAFE items exist.
- **Reviewed directly, no finding file:** `tools/rpcdiff/report.py` (262 lines, read in full).
- **Upstream checks:**
  - `upstream/libtransmission/rpcimpl.cc` and `api-compat.cc` (scripted window and marker check);
  - `variant-json.cc:202` and `benc.h:79` (depth limits);
  - `block-info.cc:11-26`;
  - `values.h:19`;
  - `handshake.h:241-249`;
  - `session.cc:766` and `session-thread.cc:234` (SIGPIPE).
- **Callers and harness context checked:**
  - `scripts/rpc-diff.sh:66-80,165-174`;
  - `scripts/disk-compat.sh:41,58`;
  - `scripts/docker-smoke.sh:303,338`;
  - `docker/soak/daemon-entry.sh:16`;
  - `LEDGER.csv` (229 `yes` rows);
  - `tools/difftest/lib-curlauth.sh`, `lib-programs.sh:1-70` and `lib-remote.sh:1-25,135-146` in full.
- **Ledger cross-check, as overridden:** `docs/audit/review/tools-sys-infra.md` A15-B rows and "Housekeeping and tooling" (HK1-HK14), and `docs/audit/PLAN-units-bugs.md` BUG-53. No duplicates; twins are cited.
- **Not done (per the brief overrides):** the ledger sweep step 3 beyond the above; builds and tool runs.

## Proposed BUG units

Adopted as BUG-56..BUG-61 in `docs/audit/PLAN-units-bugs.md` (HK-12, COORD 3).

### BUG-56 swarm lab servers: HK12-B1, HK12-B2, HK12-B3, HK12-B4, HK12-B5, HK12-B6
- What: harden the DHT lab (type and port checks, a guard around `handle`, a strict bencode with no negative lengths, ideally R1's shared helper); swap the tracker allow list under `LOCK`; validate the `ut_udp` mode and keep the dead-tracker socket referenced; end the webseed send loop on a short read.
- Where: `tools/swarm/dhtlab.py:54-67,126-184`; `tools/swarm/tracker.py:114-115,220-225`; `tools/swarm/ut_udp.py:64-65,176`; `tools/swarm/webseed.py:121-126`.
- Low · G0, GS (u7-dht-* ×2, u7-trk-*, tracker-smoke*, a webseed scenario), `tools/swarm/ut_udp.sh normal` both kinds · none (with HK9/A15-B16 route fix if done first) · y · sonnet · S

### BUG-57 soak and stall measurement: HK12-B7, HK12-B8, HK12-B9, HK12-B10, HK12-B11, HK12-B12, HK12-B28, HK12-B29, HK12-B30
- What: add the missing failure-counter keys; flag missing logs; tighten the panic regex (one shared pattern); fix the small-`n` catalogue; keep HOLDS consistent after a failed remove or readd; snapshot SAMPLE-NOW before sampling; kill the leftover u10c workload; count the final gap in `maxgap`; undo chaos ops in `finally`.
- Where: `tools/soak/analyse.py:21-22,50-54,311-312,361-363`; `tools/soak/driver.py:200-203,424-451,645`; `tools/soak/sampler.py:113-118`; `tools/u10c/measure.py:67-71`; `tools/u11/stall.py:96-111,247-299`.
- Medium (B29 feeds the BUG-09 gate) · G0, analyse.py on the committed soak fixture (`ci-logs/soak-p4`: only the reference column and the panic counts change, as explained), `scripts/u11.sh` short run · land before BUG-09 · y · sonnet · M

### BUG-58 rpcdiff and diskcompat harness: HK12-B13, HK12-B14, HK12-B15, HK12-B16, HK12-B17, HK12-B18, HK12-B19, HK12-B20, HK12-B21, HK12-B22
- What: make `capture_remote` fail on a dead daemon; reject unknown template tokens; diff table rows by length; record `settle` timeouts; make `report.py` flag missing groups (exit 1 for A15-B6) and fix the resume `ratio-limit`; stop `diskcompat/compare` aborting on a missing key or torrents list; ignore `peer_port` in cold2; give `scenario.py` a real exit code and one 60 s Daemon.
- Where: `tools/rpcdiff/capture_remote.py:101-124`; `tools/rpcdiff/rpcdiff.py:268,295-296,379-384,525-537`; `tools/rpcdiff/report.py:61-64,236`; `tools/diskcompat/compare.py:260-317,380,404`; `tools/diskcompat/scenario.py:72,154-155,202-221`.
- Low · G0, GRPC (difference counts unchanged except the explained settle and row-length entries), GK (cold2 `peer_port` diff disappears, the rest unchanged) · with HK11 (A15-B6 exit codes) · y · sonnet · M

### BUG-59 gate tools: HK12-B23, HK12-B24, HK12-B25, HK12-B26, HK12-B27, HK12-B41
- What: count devcheck lines with `splitlines()`; make depgraph `graph` preserve LEDGER progress columns (or refuse without `--force`) and order the test-wave pass; give pass_compare no whole-log fallback and treat `ignored` as failed; make u10d `check.py` fail on 0 cases.
- Where: `tools/devcheck/devcheck.py:15-17,88-91,120`; `tools/depgraph/depgraph.py:482-484,683-699`; `tools/pass-compare/pass_compare.py:83,95-96,107`; `tools/u10d/check.py:5-14`.
- Medium (gate false-pass, ledger wipe) · G0 (devcheck 0 findings on the current tree), `pass_compare.py` on the last CI log gives the same totals, `u10d-wide emit 1000 1 \| check.py` exits 0 · with A15-B28 (u10d exit codes) · y · sonnet · S

### BUG-60 difftest Python comparers: HK12-B31, HK12-B32, HK12-B33, HK12-B34
- What: make the ERRMSG and ERRCODE keys use `.get`; narrow the `fmt-nan` and `clients-equal_range` classes to the explained difference only; make a missing case file an error; iterate the union of input names (R2 merges `compare.py` and `compare_peer.py`).
- Where: `tools/difftest/compare.py:40-87`; `tools/difftest/compare_lib.py:35-42,58-60,86-108`; `tools/difftest/compare_peer.py:75-117`.
- Medium (B32 can hide divergences from GL's UNCLASSIFIED) · G0, GP, GL, GPe (UNCLASSIFIED and class counts unchanged on the current outputs; any newly unclassified record is explained or fixed) · none · y · sonnet · S

### BUG-61 C++ reference drivers: HK12-B35, HK12-B36, HK12-B37, HK12-B38, HK12-B39, HK12-B40
- What: add `-DNDEBUG` for `driver.cc` (one shared flags file); exit 2 on an unreadable input or bad hex; check `dup`/`fdopen`/`dup2`; clamp `buflen`; on any timeout or failed syscall in the peer session harness, emit `STATUS HARNESS` and abort.
- Where: `tools/difftest/cpp/build.sh:21`; `driver.cc:261-270`; `driver_lib.cc:99-102,154-158,198-201,608-616`; `driver_peer.cc:525-539`; `driver_peer_session.inc:14-37,100,134-136,196-210,444-483,528-537`.
- Low · G0, GP, GL, GPe (record streams unchanged), ASan run of `cpp-driver-lib` on `clients.cases` · land with BUG-53 (A15-B23..B26 Rust twins: same exit codes and HARNESS record) · n (BUG-53) · sonnet · M
