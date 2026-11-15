# P2W4 build-fix sub-wave 4g (BF4g)

Modules: `announcer_common` (`crates/libtransmission/src/announcer_common.rs`, whole `announcer-common.h`), `announcer` (`src/announcer.rs`, `announcer.h` plus `announcer.cc` in five parts, 2 sections, 2,000 upstream lines), `announcer_udp` (`src/announcer_udp.rs`, `announcer-udp.cc`, 912 lines). No test file in this sub-wave (D-074 A1; the announcer tests are W5 work). Inputs: the translator notes `docs/phase2/w4-notes/T4g-1.md` .. `T4g-9.md`, `T4g-common.md`, and the reassembly record D-101.

The first `cargo check` after lib.rs registration gave 70 errors (name resolution and type errors). Most were missing stub members, missing imports and two translation slips. The second check gave 2 errors, the third 1, and the fourth 0. Then the full CI ran under `target/linux2` (D-092), foreground only, with `timeout 1500` on the container command. No other container was touched.

## Changes

- `lib.rs` regenerated with `tools/gen-mods/gen_mods.py` (BF4f method): `announcer_common`, `announcer_udp`, `announcer` are real modules; `announcer_http` is a stub (`#[path = "stubs/announcer_http.rs"]`).
- `stubs/announcer.rs` deleted (`git rm`). `stubs/announcer_http.rs` created (D-022 form, `unimplemented!` bodies, superseded in W5 5a).
- `peer_mgr.rs`: the three `tr_announcerAddBytes(…, TR_ANN_*, …)` calls pass `TR_ANN_* as i32` (`announcer.h` declares the enum with `uint8_t` underlying type, the function takes `int`).
- `stubs/torrent.rs`, `stubs/session.rs`: forward-stub members the announcer modules name (table below).
- `shim/conc.rs`: `AsyncFuture::is_ready()` (see announcer_udp.500).
- `announcer.rs`, `announcer_udp.rs`: the fixes in the classification table.
- `DEVIATIONS.md`: WITHDRAWN peer_mgr.655; DEV announcer.500, .501, .502, announcer_udp.500, .501.
- `UPSTREAM_BUGS.md`, `announcer.rs` anchor, `DEVIATIONS.md` announcer.200 text: `UB-announcer-001` renumbered to `UB-announcer-200` (D-101).
- SAFETY notes: 12 `unsafe` sites in `announcer.rs` (9) and `announcer_udp.rs` (3) had no `// SAFETY:` line directly above (count-unsafe MISSING). One sentence each was added (comment only, RULEBOOK 7; not a deviation, as in BF4f).
- No `//|` or `//@` line was changed (`git diff` shows 0 marker lines). `line-check --upstream upstream` is OK for `announcer_common.rs` (241), `announcer.rs` (2 sections, 2000), `announcer_udp.rs` (912), and `peer_mgr.rs` (2 sections, 3579).
- No test file, assertion, or `#[test]` was changed or removed.

## Classification

Per D-093(a), fixes of code translation errors are corrections recorded here, not DEVs. Fixes of compile-form or representation changes that the rules do not name are DEVs (second table). Each compile error of the first check is in one of the two tables.

### Corrections (no DEV row)

| Item | Sites | Class |
|---|---|---|
| Missing imports: `crate::net::*`, `crate::announcer_udp::*`, `std::ffi::c_void`, `std::ptr::null_mut` | `announcer.rs` (top of the module) | code translation error (import gap, R1.3/R4.26) |
| `$tier.buildLogName()` in `tr_logAddDebugTier!` / `ErrorTier` / `WarnTier` / `TraceTier` passed an owned `Vec<u8>` where the log macro takes `&[u8]` | `announcer.rs` (4 macros) | code translation error (borrow of an owned result: `&`) |
| `publishError`, `publishWarning`, `publishErrorClear` take `Option<&mut tr_tier>` (nullable `tr_tier*`); callers passed `&mut tr_tier` | `announcer.rs` (3 sites) | code translation error (nullable pointer, `Some(&mut *tier)`) |
| `auto announce_list = tor->announce_list()` (a copy) | `announcer.rs` `getAnnounceList` | code translation error (copy, R4.9: `.clone()`) |
| `announce_list.add(defaultTrackers)` picked the string overload; upstream is the `tr_announce_list const&` overload | `announcer.rs` `getAnnounceList` | code translation error (overload ordinal, R2.2: `add__3`) |
| `set_global_address(tr_address const&)` called by value | `announcer.rs` (1) | code translation error (const& parameter, `&`) |
| `on_announce_error`: a by-value parameter that the body assigns lacked `mut` | `announcer.rs:2033` | code translation error (binding mutability) |
| `#[derive(Clone)]` on `tau_announce_request`: upstream copy is deleted (`StackBuffer(StackBuffer const&) = delete`, tr-buffer.h:260), so the struct is not copyable | `announcer_udp.rs` | code translation error (derive not in upstream) |
| `tr_announcer_udp_impl::new` took `&mut tau_tracker__Mediator` for the stored `Mediator&` (R4.2.5 says raw pointer; the field already was one) | `announcer_udp.rs` | code translation error (stored reference parameter, raw pointer) |
| `TR_ANN_UP/DOWN/CORRUPT` (u8 constants, R4.23) passed to `int type` | `peer_mgr.rs` (3 sites) | code translation error (C++ integral promotion made explicit: `as i32`) |
| 12 `unsafe` sites without a SAFETY line | `announcer.rs`, `announcer_udp.rs` | comment only (RULEBOOK 7) |
| `UB-announcer-001` -> `UB-announcer-200` | `announcer.rs`, `UPSTREAM_BUGS.md`, `DEVIATIONS.md` (announcer.200 text) | rename (D-101) |

### DEV rows (category `compile` unless noted; BF range)

| Id | Site | Reason |
|---|---|---|
| announcer.500 | `stubs/torrent.rs` (field and impl block) | D-022/D-098(4) stub group: `tr_torrent` members `torrent_announcer`, `announce_list` (returns `&`, callers clone), `announce_key`, `is_partial_seed`, `has_total` |
| announcer.501 | `stubs/session.rs` (field and impl block) | D-022/D-098(4) stub group: `tr_session` members `announcer_` (`Option<Box<dyn tr_announcer>>`), `defaultTrackers`, `shouldScrapePausedTorrents`, `set_global_address` |
| announcer.502 | `stubs/announcer_http.rs` | D-022/D-037/D-098(4) stub group: the four announcer-http items (`tr_tracker_http_announce`, `tr_tracker_http_scrape`, `tr_announcerParseHttpAnnounceResponse`, `tr_announcerParseHttpScrapeResponse`) |
| announcer_udp.500 (`replaced-library`) | `announcer_udp.rs:842` | the zero-duration poll `wait_for(0ms) == ready` (announcer-udp.cc:439) is `shim::AsyncFuture::is_ready()` (`JoinHandle::is_finished`); the replaced future has no timed wait, and the duration is always zero here |
| announcer_udp.501 | `announcer_udp.rs:1632` (`create`) | `Box<dyn tr_announcer_udp>` is `'static`, but the impl stores only a raw mediator pointer; the mediator's object lifetime bound is erased by `std::mem::transmute` (SAFETY note at the site) |

Test failures: none. The first run had no test failures to classify (the tests were not built until the compile errors were gone); the final run has 544 passed, 0 failed, 9 ignored, so no test-side classification row is needed.

## Stub items (D-022 / D-037)

| File | Before (BF4f, D-099 baseline) | After (BF4g) | Change |
|---|---|---|---|
| `stubs/announcer.rs` | 1 (`tr_announcerAddBytes`) | deleted | -1 (announcer is real) |
| `stubs/announcer_http.rs` | none | 4 | +4 (DEV announcer.502) |
| `stubs/session.rs` | 155 | 158 | +3 (`defaultTrackers`, `shouldScrapePausedTorrents`, `set_global_address`; field `announcer_`, a field, is not counted) (DEV announcer.501) |
| `stubs/torrent.rs` | 145 | 149 | +4 (`announce_list`, `announce_key`, `is_partial_seed`, `has_total`; field `torrent_announcer` not counted) (DEV announcer.500) |
| `stubs/torrent_ctor.rs`, `stubs/rpcimpl.rs` | 21, 1 | 21, 1 | none |
| total | 323 | 333 | `scripts/count-stubs.sh` reports 5 files |

The BF4f report stated 322; the D-099 baseline is 323 (HEAD counts: torrent 145, session 155, announcer 1, ctor 21, rpcimpl 1).

## Evidence

- `scripts/ci-inner.sh` under linux2 (`ci-logs/ci-run-p2w4-BF4g.log`, rerun after the last edit): **CI PASSED** (fmt, build, clippy `-D warnings`, workspace tests, line-check of 127 translated files and self-test, count-unsafe with MISSING 0; TOTAL unsafe 2367, SAFETY 2357).
- `cargo test --workspace -- --test-threads=1` (`ci-logs/cargo-test-p2w4-BF4g.log`, sum of `test result` lines): **544 passed, 0 failed, 9 ignored**.
- `tools/pass-compare/pass_compare.py` over the 36 files of BF4f (34 + net-test + tr-peer-info-test) against the cargo log (`ci-logs/pass-compare-p2w4-BF4g.log`): **367 expected, 367 passed, 0 failed, 0 missing**, 7 extra (as before).
- `scripts/count-unsafe.sh`: MISSING 0.
- `scripts/count-stubs.sh`: 5 stub files, 333 forward-stub items (baseline 323).
- line-check (`target/host/debug/line-check --upstream upstream`): OK for `announcer_common.rs`, `announcer.rs`, `announcer_udp.rs`, `peer_mgr.rs`.

## Notes for review

- `shim/conc.rs` is a done module. It gains one method (`AsyncFuture::is_ready`). The change is recorded under announcer_udp.500; the reviewer may want it as its own shim entry.
- announcer_udp.501: `create` keeps the upstream signature `(mediator: &mut dyn ...) -> Option<Box<dyn ...>>` (the notes say other parts depend on it). A signature with a `'static` mediator bound was the alternative; it would push a lifetime requirement onto the W5 callers.
- The forward stubs are not reached by any passing test: the announcer modules are not run by a scheduled test before W5. The new announcer_http, session and torrent stub items are carried for W5 (D-097(i)).
- The build ran one cargo command at a time, in the foreground, under `CARGO_TARGET_DIR=/w/target/linux2`. The `cargo2.lock` file was not taken (the host has no `flock`, and nothing else built at the same time). The hung container from BF4e was not touched.
- `DECISIONS.md` and `LEDGER.csv` were not edited (COORD-owned). The D-101 rename is in `UPSTREAM_BUGS.md` and `DEVIATIONS.md`.
